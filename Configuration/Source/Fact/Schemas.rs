//! # Fact::Schemas: the declarations VSCode's source makes, as typed contracts
//!
//! ## Contract
//!
//! - `From(<Text>, <Program>) -> Vec<Store::Schema::Type>`: every top-level
//!   interface, type alias, class or enum declaration with name, kind, line,
//!   members, heritage names and holes.
//! - `Declared(<Types>) -> Vec<Store::Schema::Type>`: the `vscode.d.ts`
//!   declaration inventory's interfaces, classes, enums and type aliases as
//!   `Store::Schema` rows with module `vscode.d.ts` and derivation
//!   `oxc:vscode-types-declared`.
//! - `MUST` record a member's `Kind` as `method` when its signature has a `(`
//!   before any `:` and `property` otherwise (mechanism: `MemberKind::Fn`).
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
//! - Leaves `ID`, `Module`, `Side` and `SourceSha256` empty or `None` for the
//!   scan to fill.
//! - `Declared` rows carry names only: `Schema::Types` keeps no line, member or
//!   hole data, and events, namespaces, variables and functions are not mapped
//!   because `Store::Schema` kinds are interface, type, class and enum.
//!
//! Cohesive mechanism: `From` and `Collector` are one declaration visitor; the
//! slice, line, base, hole and member helpers run on its state.
//!
//! Because: boundaries, traits and typed holes need the declaration surface,
//! not just service ids; a hole is explicit evidence.

pub mod MemberKind;

pub mod MemberName;

use oxc_ast::ast::{
	Class,
	Declaration,
	TSEnumDeclaration,
	TSInterfaceDeclaration,
	TSTypeAliasDeclaration,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// Collect the declaration schemas from one parsed program.
pub(crate) fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Schema::Type> {
	let mut Collector = Collector {
		Lines:crate::Fact::Match::Extract::Index::Struct::New(Text),

		Out:Vec::new(),

		Text,
	};

	Collector.visit_program(Program);

	Collector.Out
}

/// Collect the declared `vscode.d.ts` types from the parsed inventory.
pub fn Declared(
	Types:&crate::Schema::Types::Types,
) -> Vec<Store::Schema::Type> {
	let mut Out:Vec<Store::Schema::Type> = Vec::new();

	let Groups = [
		("interface", &Types.Interfaces),
		("class", &Types.Classes),
		("enum", &Types.Enums),
		("type", &Types.Aliases),
	];

	for (Kind, Names) in Groups {
		for Name in Names {
			Out.push(Declared_Type(Kind, Name));
		}
	}

	Out
}

/// Build one declared `vscode.d.ts` schema row.
fn Declared_Type(Kind:&str, Name:&str) -> Store::Schema::Type {
	Store::Schema::Type {
		Derivation:String::from("oxc:vscode-types-declared"),

		Extends:Vec::new(),

		Holes:Vec::new(),

		ID:format!("vscode.d.ts#{Name}"),

		Kind:Kind.to_string(),

		Line:None,

		Members:Vec::new(),

		Module:String::from("vscode.d.ts"),

		Name:Name.to_string(),

		Side:String::from("unknown"),

		SourceSha256:None,
	}
}

/// Collects top-level declarations and their members.
struct Collector<'a> {
	/// The full source text.
	Text:&'a str,

	/// The line index of `Text`.
	Lines:crate::Fact::Match::Extract::Index::Struct,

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
	fn Line(&self, Start:u32) -> u32 { self.Lines.Line(Start) }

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

			ID:String::new(),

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
		if (Text.contains("extends ")
			|| Text.contains("infer ")
			|| Text.contains("keyof ")
			|| Text.contains("typeof "))
			|| (Text.contains(": any") || Text.contains(" any,"))
		{
			vec![Store::Schema::Hole {
				Expected:String::from("Type"),

				Text:Text.to_string(),
			}]
		} else {
			Vec::new()
		}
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
		let mut One = self.Base(
			"class",
			R!(It
			.id
			.as_ref()
			.map(|Each| Each.name.to_string())
			|> Default),
			It.span(),
		);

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
			Kind:MemberKind::Fn(&Text).to_string(),

			Name:MemberName::Fn(&Text),

			Signature:Text.clone(),
		});

		One.Holes.extend(self.Holes_Of(&Text));
	}
}
