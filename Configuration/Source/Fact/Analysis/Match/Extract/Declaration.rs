//! # Fact::Analysis::Match::Extract::Declaration: the variable declaration a statement holds
//!
//! ## Contract
//!
//! - `Fn(&Statement) -> Option<&VariableDeclaration>`: the declaration of a
//!   bare `const`/`let` (`Statement::VariableDeclaration`) or an exported one
//!   (`Statement::ExportDeclaration` wrapping a variable declaration).
//! - Refuses any other statement kind with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Recognises variable declarations only; a function, class or enum
//!   declaration answers `None`.
//! - Does not look inside a block or a nested statement list.

/// The variable declaration a top-level statement holds.
pub fn Fn<'a>(
	Statement:&'a Statement<'a>,
) -> Option<&'a VariableDeclaration<'a>> {

	match Statement {
		Statement::VariableDeclaration(Decl) => Some(Decl.as_ref()),

		Statement::ExportDeclaration(Export) => {
			match &Export.declaration {
				Declaration::VariableDeclaration(Decl) => Some(Decl.as_ref()),

				_ => None,
			}
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Declaration,
	Statement,
	VariableDeclaration,
};
