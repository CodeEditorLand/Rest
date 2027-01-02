//! # Test::Build::Extension::Syntax::Detector::ImplVisit: ESM-only AST node visitor
//!
//! ## Contract
//!
//! - `Visit` impl for the detector state: marks import/export declarations and `import.meta` as ESM-only.
//!
//! ## Limits
//!
//! - Does not walk child nodes; only the listed node kinds are visited.

impl<'a> Syntactic::TypeScript::Traverse::Visit<'a> for super::State::Struct {
	fn visit_import_declaration(
		&mut self,

		_It: &Syntactic::TypeScript::Oxc::Ast::ast::ImportDeclaration<'a>,
	) {
		self.Found = true;
	}

	fn visit_export_declaration(
		&mut self,

		_It: &Syntactic::TypeScript::Oxc::Ast::ast::ExportDeclaration<'a>,
	) {
		self.Found = true;
	}

	fn visit_export_named_declaration(
		&mut self,

		_It: &Syntactic::TypeScript::Oxc::Ast::ast::ExportNamedDeclaration<'a>,
	) {
		self.Found = true;
	}

	fn visit_export_from_declaration(
		&mut self,

		_It: &Syntactic::TypeScript::Oxc::Ast::ast::ExportFromDeclaration<'a>,
	) {
		self.Found = true;
	}

	fn visit_export_default_declaration(
		&mut self,

		_It: &Syntactic::TypeScript::Oxc::Ast::ast::ExportDefaultDeclaration<
			'a,
		>,
	) {
		self.Found = true;
	}

	fn visit_export_all_declaration(
		&mut self,

		_It: &Syntactic::TypeScript::Oxc::Ast::ast::ExportAllDeclaration<'a>,
	) {
		self.Found = true;
	}

	fn visit_import_meta(
		&mut self,

		_It: &Syntactic::TypeScript::Oxc::Ast::ast::ImportMeta,
	) {
		self.Found = true;
	}
}
