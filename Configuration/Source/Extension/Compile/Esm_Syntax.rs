//! # Extension::Compile::Esm_Syntax: whether a compiled module still has ESM
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> bool`: parses `<Text>` as an ES module and returns whether
//!   the AST contains static `import`/`export` declarations or `import.meta`.
//! - `MUST` ignore `import`/`export` words inside comments, strings, template
//!   literals and ordinary identifiers, and MUST NOT flag a dynamic
//!   `import(...)` expression, which is valid in CommonJS output (mechanism:
//!   OXC parser and `Visit`).
//! - `MUST` fall back to the line-prefix scan only when the parser reports
//!   diagnostics, so malformed text still gets the conservative answer.
//!
//! ## Limits
//!
//! - TypeScript-only export forms are not relevant here (extension output is
//!   JavaScript); a parse error falls back to the line-prefix heuristic.
//! - `import(...)` is not treated as stale ESM syntax.

/// Whether `Text` still contains ESM-only syntax.
pub(in crate::Extension::Compile) fn Fn(Text:&str) -> bool {

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed:Syntactic::TypeScript::Oxc::Parser::ParserReturn =
		Syntactic::TypeScript::Parse::Fn::Fn(
			&Allocator,

			Text,

			Syntactic::TypeScript::Oxc::SourceType::mjs(),
		);

	if !Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).is_empty()

		|| Parsed.fatal_error
	{
		return Heuristic(Text);
	}

	let mut Detector = Detector { Found:false };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Detector);

	Detector.Found
}

/// The pre-AST line scan kept only as a malformed-input fallback.
fn Heuristic(Text:&str) -> bool {

	for Line in Text.lines() {
		let Line = Line.trim_start_matches('\u{feff}').trim_start();

		if Line.starts_with("import ")

			|| Line.starts_with("import{")

			|| Line.starts_with("import*")

			|| Line.starts_with("import.meta")

			|| Line.starts_with("export ")

			|| Line.starts_with("export{")

			|| Line.starts_with("export*")

		{
			return true;
		}
	}

	false
}

/// Collects whether any ESM-only node was visited.
struct Detector {

	Found:bool,
}

impl<'a> Visit<'a> for Detector {

	fn visit_import_declaration(&mut self, _It:&ImportDeclaration<'a>) {
		self.Found = true;
	}

	fn visit_export_declaration(&mut self, _It:&ExportDeclaration<'a>) {
		self.Found = true;
	}

	fn visit_export_named_declaration(
		&mut self,

		_It:&ExportNamedDeclaration<'a>,
	) {
		self.Found = true;
	}

	fn visit_export_from_declaration(
		&mut self,

		_It:&ExportFromDeclaration<'a>,
	) {
		self.Found = true;
	}

	fn visit_export_default_declaration(
		&mut self,

		_It:&ExportDefaultDeclaration<'a>,
	) {
		self.Found = true;
	}

	fn visit_export_all_declaration(&mut self, _It:&ExportAllDeclaration<'a>) {
		self.Found = true;
	}

	fn visit_import_meta(&mut self, _It:&ImportMeta) { self.Found = true; }
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		ExportAllDeclaration,
		ExportDeclaration,
		ExportDefaultDeclaration,
		ExportFromDeclaration,
		ExportNamedDeclaration,
		ImportDeclaration,
		ImportMeta,
	},
	Traverse::Visit,
};

#[cfg(test)]
mod Tests;
