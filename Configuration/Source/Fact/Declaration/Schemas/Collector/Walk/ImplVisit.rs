//! # Fact::Declaration::Schemas::Collector::ImplVisit: dispatch declaration kinds
//!
//! ## Contract
//!
//! - `Visit::visit_declaration`: collects one declaration by kind, then walks
//!   into it.
//!
//! ## Limits
//!
//! - Only interface, type alias, class and enum declarations are collected.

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

use Syntactic::TypeScript::Oxc::Ast::ast::Declaration;
use Syntactic::TypeScript::Traverse::{Visit, walk};

use super::super::Struct as Collector;
