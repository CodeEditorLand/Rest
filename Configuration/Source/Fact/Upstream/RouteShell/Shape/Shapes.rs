//! # Fact::Upstream::RouteShell::Shapes: Wind's route id to shell map
//!
//! ## Contract
//!
//! - `Fn(&Program) -> BTreeMap<String, String>`: reads the top-level
//!   `RouteCatalog` object literal and maps each entry's id to its
//!   `Shape.Shell` string; a missing `Shape` or `Shell` contributes no entry.
//! - Refuses a malformed entry by skipping it (mechanism: `Option`/`continue`).
//!
//! ## Limits
//!
//! - Reads only a top-level `RouteCatalog` object literal; spreads, computed
//!   keys and imported rows are not followed.
//! - A duplicate id overwrites the earlier entry.

/// The `RouteID -> Shape.Shell` map from a parsed `RouteCatalog.ts` program.
pub fn Fn(Program:&Program<'_>) -> BTreeMap<String, String> {

	let mut Out:BTreeMap<String, String> = BTreeMap::new();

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

			if Ident.name.as_str() != "RouteCatalog" {
				continue;
			}

			let Some(Expression::ObjectExpression(Table)) = &Declarator.init
			else {
				continue;
			};

			for TableProp in &Table.properties {
				let ObjectPropertyKind::ObjectProperty(TableProp) = TableProp
				else {
					continue;
				};

				let Some(ID) = super::Key::Fn(&TableProp.key) else {
					continue;
				};

				let Expression::ObjectExpression(Entry) = &TableProp.value
				else {
					continue;
				};

				for EntryProp in &Entry.properties {
					let ObjectPropertyKind::ObjectProperty(EntryProp) =
						EntryProp
					else {
						continue;
					};

					if super::Key::Fn(&EntryProp.key).as_deref()

						!= Some("Shape")

					{
						continue;
					}

					let Expression::ObjectExpression(Shape) = &EntryProp.value
					else {
						continue;
					};

					for ShapeProp in &Shape.properties {
						let ObjectPropertyKind::ObjectProperty(ShapeProp) =
							ShapeProp
						else {
							continue;
						};

						if super::Key::Fn(&ShapeProp.key).as_deref()

							!= Some("Shell")

						{
							continue;
						}

						if let Some(Shell) = super::Text::Fn(&ShapeProp.value) {
							Out.insert(ID.clone(), Shell);
						}
					}
				}
			}
		}
	}

	Out
}

use std::collections::BTreeMap;

use Syntactic::TypeScript::Oxc::Ast::ast::{
	BindingPattern,
	Expression,
	ObjectPropertyKind,
	Program,
};
