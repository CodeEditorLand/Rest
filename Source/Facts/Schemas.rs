//! # Facts::Schemas: the declarations VSCode's source makes, as typed contracts
//!
//! ## What this is
//!
//! Every top-level TypeScript declaration (interface, type alias, class, enum) in the
//! pinned upstream source: name, kind, module, line, file digest, side, members (name +
//! signature text as evidence), heritage names and holes (types the derivation cannot
//! resolve yet, named with what is expected).
//!
//! ## Why it exists
//!
//! Boundaries, traits and typed holes need the declaration surface, not just service
//! ids. The record is evidence and model together; a hole is explicit and blocking.
//!
//! ## What it refuses
//!
//! - A file that does not parse: counted as skipped, never guessed at.
//! - A test fixture: declarations under `/test/` are not part of the product surface.
//! - A member whose type text is conditional/infer/any: recorded as a hole, not as a
//!   concrete type.

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	Class, Declaration, TSEnumDeclaration, TSInterfaceDeclaration, TSSignature,
	TSTypeAliasDeclaration,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::GetSpan;

use crate::Layout;

/// The derived records and how much of the tree they rest on.
pub struct Outcome {
	pub Schemas:Vec<Store::Schema::Type>,

	pub Scanned:usize,

	pub Skipped:usize,
}

/// Derive the declaration schemas as store records.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<Outcome> {
	let Root = Path::new(Paths.Dependency).join(Paths.Source);

	let mut Found:Vec<Store::Schema::Type> = Vec::new();

	let mut Scanned = 0usize;

	let mut Skipped = 0usize;

	for Each in walkdir::WalkDir::new(&Root) {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		if crate::Classify::Extension::Fn(Path) != Some("ts") {
			continue;
		}

		let Relative = Path
			.strip_prefix(&Root)
			.map(|Each| Each.to_string_lossy().replace('\\', "/"))
			.unwrap_or_default();

		if Relative.contains("/test/") || Relative.starts_with("test/") {
			continue;
		}

		let Text = match std::fs::read_to_string(Path) {
			Ok(Each) => Each,

			Err(_) => {
				Skipped += 1;

				continue;
			}
		};

		let Sha = match Store::Publish::Digest(Path) {
			Ok(Each) => Each,

			Err(_) => {
				Skipped += 1;

				continue;
			}
		};

		let Allocator = Allocator::default();

		let Kind = crate::Classify::SourceType::Fn(&Path.to_string_lossy());

		let Parsed = Parser::new(&Allocator, &Text, Kind).parse();

		if !Parsed.diagnostics.is_empty() {
			Skipped += 1;

			continue;
		}

		Scanned += 1;

		let Side = crate::Facts::Services::Side_Of(&Relative);

		let mut Collector = Collector {
			Text:&Text,

			Out:Vec::new(),
		};

		Collector.visit_program(&Parsed.program);

		for mut One in Collector.Out {
			One.Id = format!("{}#{}", Relative, One.Name);

			One.Module = Relative.clone();

			One.SourceSha256 = Some(Sha.clone());

			One.Side = Side.clone();

			Found.push(One);
		}
	}

	Found.sort_by(|A, B| A.Key().cmp(B.Key()));

	Found.dedup_by(|A, B| A.Id == B.Id);

	Ok(Outcome {
		Schemas:Found,

		Scanned,

		Skipped,
	})
}

/// Collects top-level declarations and their members.
struct Collector<'a> {
	Text:&'a str,

	Out:Vec<Store::Schema::Type>,
}

impl<'a> Collector<'a> {
	fn Slice(&self, Start:u32, End:u32) -> String {
		let From = (Start as usize).min(self.Text.len());

		let To = (End as usize).min(self.Text.len());

		self.Text[From..To]
			.split_whitespace()
			.collect::<Vec<_>>()
			.join(" ")
	}

	fn Line(&self, Start:u32) -> u32 {
		let At = (Start as usize).min(self.Text.len());

		self.Text[..At].bytes().filter(|Each| *Each == b'\n').count() as u32 + 1
	}

	fn Base(&mut self, Kind:&str, Name:String, Span:oxc_span::Span) -> Store::Schema::Type {
		Store::Schema::Type {
			Id:String::new(),

			Kind:Kind.to_string(),

			Name,

			Module:String::new(),

			Line:Some(self.Line(Span.start)),

			SourceSha256:None,

			Side:String::new(),

			Extends:Vec::new(),

			Members:Vec::new(),

			Holes:Vec::new(),

			Derivation:String::from("oxc:declaration"),
		}
	}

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
		.take_while(|Each| Each.is_alphanumeric() || *Each == '_' || *Each == '$')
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
	fn visit_declaration(&mut self, It:&Declaration<'a>) {
		match It {
			Declaration::TSInterfaceDeclaration(One) => self.Interface(One),

			Declaration::TSTypeAliasDeclaration(One) => self.Alias(One),

			Declaration::ClassDeclaration(One) => self.Class(One),

			Declaration::TSEnumDeclaration(One) => self.Enum(One),

			_ => {}
		}

		walk::walk_declaration(self, It);
	}
}

impl<'a> Collector<'a> {
	fn Interface(&mut self, It:&TSInterfaceDeclaration<'a>) {
		let mut One = self.Base("interface", It.id.name.to_string(), It.span());

		One.Extends = It
			.extends
			.iter()
			.map(|Each| self.Slice(Each.expression.span().start, Each.expression.span().end))
			.collect();

		for Each in &It.body.body {
			self.Push_Member(&mut One, Each.span());
		}

		self.Out.push(One);
	}

	fn Alias(&mut self, It:&TSTypeAliasDeclaration<'a>) {
		let mut One = self.Base("type", It.id.name.to_string(), It.span());

		let Text = self.Slice(It.type_annotation.span().start, It.type_annotation.span().end);

		One.Members.push(Store::Schema::Member {
			Name:It.id.name.to_string(),

			Kind:String::from("alias"),

			Signature:Text.clone(),
		});

		One.Holes = self.Holes_Of(&Text);

		self.Out.push(One);
	}

	fn Class(&mut self, It:&Class<'a>) {
		let Name = It
			.id
			.as_ref()
			.map(|Each| Each.name.to_string())
			.unwrap_or_default();

		let mut One = self.Base("class", Name, It.span());

		if let Some(Super) = &It.super_class {
			One.Extends.push(self.Slice(Super.span().start, Super.span().end));
		}

		if let Some(Implements) = &It.implements {
			for Each in Implements {
				One.Extends
					.push(self.Slice(Each.expression.span().start, Each.expression.span().end));
			}
		}

		for Each in &It.body.body {
			self.Push_Member(&mut One, Each.span());
		}

		self.Out.push(One);
	}

	fn Enum(&mut self, It:&TSEnumDeclaration<'a>) {
		let mut One = self.Base("enum", It.id.name.to_string(), It.span());

		for Each in &It.body.members {
			let Text = self.Slice(Each.span().start, Each.span().end);

			let Name = Text.split('=').next().unwrap_or("").trim().to_string();

			One.Members.push(Store::Schema::Member {
				Name,

				Kind:String::from("enum"),

				Signature:Text,
			});
		}

		self.Out.push(One);
	}

	fn Push_Member(&mut self, One:&mut Store::Schema::Type, Span:oxc_span::Span) {
		let Text = self.Slice(Span.start, Span.end);

		if Text.is_empty() {
			return;
		}

		One.Members.push(Store::Schema::Member {
			Name:Member_Name(&Text),

			Kind:Member_Kind(&Text).to_string(),

			Signature:Text.clone(),
		});

		One.Holes.extend(self.Holes_Of(&Text));
	}
}

/// Keep the TSSignature import used (the member walk reads spans from it).
#[allow(dead_code)]
fn _Member_Spans(Body:&[TSSignature<'_>]) -> Vec<oxc_span::Span> {
	Body.iter().map(|Each| Each.span()).collect()
}
