//! # Fact::Upstream::LifecyclePhase::From::Fn: the `LifecyclePhase` enum as rows
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program) -> Vec<Row>`: finds the top-level `LifecyclePhase`
//!   enum declaration and reflects its members in declaration order through
//!   `Rows::Fn`.
//! - Refuses a program with no such enum with an empty list (mechanism: loop
//!   fallthrough).
//!
//! ## Limits
//!
//! - Reads the first matching top-level declaration only; a nested enum or a
//!   second declaration with the same name is not visited.
//! - Only the literal enum name `LifecyclePhase` is recognised.

/// Collect every member of the `LifecyclePhase` enum from one parsed program.
pub fn Fn(
	Text: &str,

	Program: &Program<'_>,
) -> Vec<Common::LifecyclePhase::Row::Row> {
	for Each in &Program.body {
		let Some(Decl) = Declaration::Fn(Each) else {
			continue;
		};

		if Decl.id.name.as_str() != Enum::Const {
			continue;
		}

		return Rows::Fn(Decl, Text);
	}

	Vec::new()
}

use Syntactic::TypeScript::Oxc::Ast::ast::Program;

use super::{
	super::{Enum as Declaration, Rows},
	Enum,
};
