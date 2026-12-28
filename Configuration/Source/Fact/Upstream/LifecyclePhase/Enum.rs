//! # Fact::Upstream::LifecyclePhase::Enum: the enum declaration a statement holds
//!
//! ## Contract
//!
//! - `Fn(&Statement) -> Option<&TSEnumDeclaration>`: the enum declaration of a
//!   bare `enum` (`Statement::TSEnumDeclaration`) or an exported one
//!   (`Statement::ExportDeclaration` wrapping an enum declaration).
//! - Refuses any other statement kind with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Recognises enum declarations only; a variable, function or class
//!   declaration answers `None`.
//! - Does not look inside a block or a nested statement list.

/// The enum declaration a top-level statement holds.
pub fn Fn<'a>(
	Statement:&'a Statement<'a>,
) -> Option<&'a TSEnumDeclaration<'a>> {

	match Statement {
		Statement::TSEnumDeclaration(Decl) => Some(Decl.as_ref()),

		Statement::ExportDeclaration(Export) => {
			match &Export.declaration {
				Declaration::TSEnumDeclaration(Decl) => Some(Decl.as_ref()),

				_ => None,
			}
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Declaration,
	Statement,
	TSEnumDeclaration,
};
