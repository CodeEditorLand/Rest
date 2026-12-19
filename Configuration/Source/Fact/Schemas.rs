//! # Fact::Schemas: the declarations VSCode's source makes, as typed contracts
//!
//! ## Contract
//!
//! - `From(<Text>, <Program>) -> Vec<Store::Schema::Type>`: every top-level
//!   interface, type alias, class or enum declaration with name, kind, line,
//!   members, heritage names and holes.
//! - `MUST` record a member's `Kind` as `method` when its signature has a `(`
//!   before any `:` and `property` otherwise (mechanism: `Member_Kind`).
//! - `MUST` flag a type text containing `extends `, `infer `, `keyof `, `typeof
//!   `, `: any` or ` any,` as a `Hole` with expected `Type` (mechanism:
//!   `Holes_Of`).
//! - Refuses a declaration kind other than interface, type, class or enum by
//!   emitting no schema (mechanism: `match` in `visit_declaration`).
//!
//! ## Limits
//!
//! - Does not filter test fixtures: every parsed declaration is collected.
//! - Does not resolve conditional, infer, keyof, typeof or `any` types; it
//!   records a hole instead.
//! - Leaves `Id`, `Module`, `Side` and `SourceSha256` empty or `None` for the
//!   scan to fill.
//! - `_Member_Spans` is kept only so the `TSSignature` import is used.
//!
//! Because: boundaries, traits and typed holes need the declaration surface,
//! not just service ids; a hole is explicit evidence.

use oxc_ast::ast::{
	Class,
	Declaration,
	TSEnumDeclaration,
	TSInterfaceDeclaration,
	TSSignature,
	TSTypeAliasDeclaration,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// Collect the declaration schemas from one parsed program.
pub(crate) fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Schema::Type> {
	let mut Collector = Collector { Out:Vec::new(), Text };

	Collector.visit_program(Program);

	Collector.Out
}

/// Collects top-level declarations and their members.
struct Collector<'a> {
	/// The full source text.
	Text:&'a str,

	/// The declarations collected so far.
	Out:Vec<Store::Schema::Type>,
}

impl<'a> Collector<'a> {
	/// Slice `Start..End` clamped to the source and collapse whitespace.
	fn Slice(&self, Start:u32, End:u32) -> String {
		let From = (Start as usize).min(self.Text.len());

		let To = (End as usize).min(self.Text.len());

		self.Text[From..To].split_whitespace().collect::<Vec<_>>().join(" ")
	}

	/// The 1-based line at `Start`.
	fn Line(&self, Start:u32) -> u32 {
		let At = (Start as usize).min(self.Text.len());

		self.Text[..At].bytes().filter(|Each| *Each == b'\n').count() as u32 + 1
	}

	/// Build a schema row with the common defaults.
	fn Base(
		&mut self,

		Kind:&str,

		Name:String,

		Span:oxc_span::Span,
	) -> Store::Schema::Type {
		Store::Schema::Type {
			Derivation:String::from("oxc:declaration"),

			Extends:Vec::new(),

			Holes:Vec::new(),

			Id:String::new(),

			Kind:Kind.to_string(),

			Line:Some(self.Line(Span.start)),

			Members:Vec::new(),

			Module:String::new(),

			Name,

			Side:String::new(),

			SourceSha256:None,
		}
	}

	/// Holes for a type text that cannot be resolved to a concrete type.
	fn Holes_Of(&self, Text:&str) -> Vec<Store::Schema::Hole> {
		let Conditional = Text.contains("extends ")
			|| Text.contains("infer ")
			|| Text.contains("keyof ")
			|| Text.contains("typeof ");

		let Any = Text.contains(": any") || Text.contains(" any,");

		if Conditional || Any {
			vec![Store::Schema::Hole {
				Expected:String::from("Type"),

				Text:Text.to_string(),
			}]
		} else {
			Vec::new()
		}
	}
}

/// The member name: the leading identifier before `(`, `:`, `?`, `<` or space.
fn Member_Name(Text:&str) -> String {
	Text.chars()
		.take_while(|Each| {
			Each.is_alphanumeric() || *Each == '_' || *Each == '$'
		})
		.collect()
}

/// The member kind from its signature text.
fn Member_Kind(Text:&str) -> &'static str {
	let Before_Paren = Text.find('(');

	let Before_Colon = Text.find(':');

	match (Before_Paren, Before_Colon) {
		(Some(P), Some(C)) if P < C => "method",

		(Some(_), None) => "method",

		_ => "property",
	}
}

impl<'a> Visit<'a> for Collector<'a> {
	/// Collect one declaration by kind, then walk into it.
	fn visit_declaration(&mut self, It:&Declaration<'a>) {
		match It {
			Declaration::TSInterfaceDeclaration(One) => self.Interface(One),

			Declaration::TSTypeAliasDeclaration(One) => self.Alias(One),

			Declaration::ClassDeclaration(One) => self.Class(One),

			Declaration::TSEnumDeclaration(One) => self.Enum(One),

			_ => {},
		}

		walk::walk_declaration(self, It);
	}
}

impl<'a> Collector<'a> {
	/// Collect an interface declaration and its members.
	fn Interface(&mut self, It:&TSInterfaceDeclaration<'a>) {
		let mut One = self.Base("interface", It.id.name.to_string(), It.span());

		One.Extends = It
			.extends
			.iter()
			.map(|Each| {
				self.Slice(
					Each.type_name.span().start,
					Each.type_name.span().end,
				)
			})
			.collect();

		for Each in &It.body.body {
			self.Push_Member(&mut One, Each.span());
		}

		self.Out.push(One);
	}

	/// Collect a type alias as a one-member schema.
	fn Alias(&mut self, It:&TSTypeAliasDeclaration<'a>) {
		let mut One = self.Base("type", It.id.name.to_string(), It.span());

		let Text = self.Slice(
			It.type_annotation.span().start,
			It.type_annotation.span().end,
		);

		One.Members.push(Store::Schema::Member {
			Kind:String::from("alias"),

			Name:It.id.name.to_string(),

			Signature:Text.clone(),
		});

		One.Holes = self.Holes_Of(&Text);

		self.Out.push(One);
	}

	/// Collect a class declaration, its heritage and members.
	fn Class(&mut self, It:&Class<'a>) {
		let Name = R!(It
			.id
			.as_ref()
			.map(|Each| Each.name.to_string())
			|> Default);

		let mut One = self.Base("class", Name, It.span());

		match &It.heritage {
			Some(Heritage) => {
				One.Extends.push(self.Slice(
					Heritage.expression.span().start,
					Heritage.expression.span().end,
				));
			},

			None => {},
		}

		for Each in &It.implements {
			One.Extends.push(self.Slice(
				Each.expression.span().start,
				Each.expression.span().end,
			));
		}

		for Each in &It.body.body {
			self.Push_Member(&mut One, Each.span());
		}

		self.Out.push(One);
	}

	/// Collect an enum declaration and its members.
	fn Enum(&mut self, It:&TSEnumDeclaration<'a>) {
		let mut One = self.Base("enum", It.id.name.to_string(), It.span());

		for Each in &It.body.members {
			let Text = self.Slice(Each.span().start, Each.span().end);

			let Name = Text.split('=').next().unwrap_or("").trim().to_string();

			One.Members.push(Store::Schema::Member {
				Kind:String::from("enum"),

				Name,

				Signature:Text,
			});
		}

		self.Out.push(One);
	}

	/// Append one member from its span and extend holes with its type text.
	fn Push_Member(
		&mut self,

		One:&mut Store::Schema::Type,

		Span:oxc_span::Span,
	) {
		let Text = self.Slice(Span.start, Span.end);

		if Text.is_empty() {
			return;
		}

		One.Members.push(Store::Schema::Member {
			Kind:Member_Kind(&Text).to_string(),

			Name:Member_Name(&Text),

			Signature:Text.clone(),
		});

		One.Holes.extend(self.Holes_Of(&Text));
	}
}

/// Keeps the `TSSignature` import used; not called by the collector.
#[allow(dead_code)]
fn _Member_Spans(Body:&[TSSignature<'_>]) -> Vec<oxc_span::Span> {
	Body.iter().map(|Each| Each.span()).collect()
}
