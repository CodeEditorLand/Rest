//! # Fact::Upstream::RouteShell::From: the `ShellTable` rows of one parsed program
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program, <Relative>, &BTreeMap) -> Vec<Row>`: finds the
//!   top-level `ShellTable` object literal and reflects its rows in source
//!   order through `Rows::Fn`.
//! - Refuses a program with no `ShellTable` with an empty list (mechanism: loop
//!   fallthrough).
//!
//! ## Limits
//!
//! - Reads the first top-level `ShellTable` declaration only; a second one is
//!   not visited.
//! - The catalog map is passed through unchanged for the `Desktop` column.

/// Collect every `ShellTable` row from one parsed `RouteShell.ts` program.
pub fn Fn<'a>(
	Text:&str,

	Program:&Program<'a>,

	Relative:&str,

	Catalog:&BTreeMap<String, String>,
) -> Vec<Common::RouteShell::Row::Row> {

	for Each in &Program.body {
		let Some(Decl) =
			crate::Fact::Analysis::Match::Extract::Declaration::Fn(Each)

		else {
			continue;
		};

		for Declarator in &Decl.declarations {
			let BindingPattern::BindingIdentifier(Ident) = &Declarator.id
			else {
				continue;
			};

			if Ident.name.as_str() != "ShellTable" {
				continue;
			}

			let Some(Expression::ObjectExpression(Table)) = &Declarator.init
			else {
				continue;
			};

			return super::Rows::Fn(Table, Text, Relative, Catalog);
		}
	}

	Vec::new()
}

use std::collections::BTreeMap;

use Syntactic::TypeScript::Oxc::Ast::ast::{
	BindingPattern,
	Expression,
	Program,
};
