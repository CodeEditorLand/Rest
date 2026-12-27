//! # Fact::Upstream::Constants: the upstream exported constants Land mirrors
//!
//! ## Contract
//!
//! - Declares the leaves: `Pointers` (the hand-authored pointer list), `Row`
//!   (`{ Name, Value, Family, Origin }`), `Matches` (whether a path is a
//!   pointer file), `Resolve` (one constant expression through the table) and
//!   `Template` (a template literal resolved through the table).
//! - `Fn(<Text>, &Program, <Relative>) -> Vec<Row::Struct>`: resolves every
//!   requested symbol of the matching pointer entry through a top-level
//!   constant table; a value resolves through a string literal, a template
//!   (substitution-free or with identifier expressions), a constant identifier,
//!   `a + b` or parentheses around one of those.
//! - `MUST` carry the origin of every row so a consumer can point back to the
//!   upstream declaration (mechanism: `Origin`).
//! - Refuses a symbol that is absent or cannot be resolved by skipping it
//!   (mechanism: `Option`/`continue`), never by guessing.
//!
//! ## Limits
//!
//! - Reads only top-level declarations of the one matching file; an imported
//!   constant or a spread is not followed.
//! - Does not evaluate arbitrary expressions: only literals, templates,
//!   identifiers and `+` concatenation.
//!
//! Because: the managed-settings and workspace paths are upstream knowledge;
//! a pointer list lets the build re-derive them whenever VSCode updates the
//! declaring file.

pub mod Matches;

pub mod Pointers;

pub mod Resolve;

pub mod Row;

pub mod Template;

/// Collect the requested constants of the pointer entry matching `Relative`.
pub fn Fn(Text:&str, Program:&Program<'_>, Relative:&str) -> Vec<Row::Struct> {
	let Some((Suffix, Symbols)) =
		Pointers::Const.iter().find(|(Suffix, _)| Relative.ends_with(Suffix))
	else {
		return Vec::new();
	};

	let mut Constants:BTreeMap<String, (String, u32)> = BTreeMap::new();

	let mut Table:BTreeMap<String, String> = BTreeMap::new();

	let Lines = crate::Fact::Analysis::Match::Extract::Index::Struct::New(Text);

	// One pass over the top-level declarations, in declaration order: a
	// constant can refer to an earlier one (e.g. a template built from two
	// folder names). `Table` carries the resolved values incrementally, so the
	// loop stays linear in the declaration count.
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

			let Some(Init) = &Declarator.init else {
				continue;
			};

			let Some(Value) = Resolve::Fn(Init, &Table) else {
				continue;
			};

			Table.insert(Ident.name.as_str().to_string(), Value.clone());

			Constants.insert(
				Ident.name.as_str().to_string(),
				(Value, Init.span().start),
			);
		}
	}

	let mut Out:Vec<Row::Struct> = Vec::new();

	for Symbol in Symbols.iter() {
		let Some((Value, Offset)) = Constants.get(*Symbol) else {
			continue;
		};

		Out.push(Row::Struct {
			Name:(*Symbol).to_string(),

			Value:Value.clone(),

			Family:(*Suffix).to_string(),

			Origin:crate::Fact::Analysis::Match::Extract::Origin::Fn(
				&Lines, Relative, *Offset,
			),
		});
	}

	Out
}

use std::collections::BTreeMap;

use Syntactic::TypeScript::Oxc::Ast::ast::{BindingPattern, Program};
use Syntactic::TypeScript::Oxc::GetSpan;
