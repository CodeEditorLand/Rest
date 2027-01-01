//! # Fact::Upstream::Constants: the upstream exported constants Land mirrors
//!
//! ## Contract
//!
//! - Declares the leaves: `Row` (`{ Name, Value, Family, Origin }`), `Resolve`
//!   (one constant expression through the table) and `Template` (a template
//!   literal resolved through the table). No pointer file list exists: every
//!   scanned upstream TypeScript file contributes its exported top-level string
//!   constants.
//! - `Fn(<Text>, &Program, <Relative>) -> Vec<Row::Struct>`: resolves every
//!   exported `const` declaration of the file through a top-level constant
//!   table; a value resolves through a string literal, a template
//!   (substitution-free or with identifier expressions), a constant identifier,
//!   `a + b` or parentheses around one of those. Non-exported top-level
//!   constants feed the resolution table but are never emitted as rows.
//! - `MUST` carry the origin of every row so a consumer can point back to the
//!   upstream declaration (mechanism: `Origin`) and the declaring file path as
//!   `Family`; duplicate symbol names across files each produce their own row.
//! - Refuses a symbol that cannot be resolved by skipping it (mechanism:
//!   `Option`/`continue`), never by guessing; a VS Code version without a
//!   symbol simply emits no row for it (version/digest provenance is recorded
//!   by `Fact::Manifest`/`FactSnapshot`).
//!
//! ## Limits
//!
//! - Reads only top-level declarations of the one file; an imported constant or
//!   a spread is not followed.
//! - Does not evaluate arbitrary expressions: only literals, templates,
//!   identifiers and `+` concatenation; non-string values (numbers, booleans)
//!   are not rows.
//!
//! Because: upstream path constants are VS Code knowledge; deriving them from
//! the scanned files removes the hand-maintained pointer list while keeping the
//! exact declaring file and line in every row.

pub mod Resolve;

pub mod Row;

pub mod Template;

/// Collect every exported string constant of one upstream file.
pub fn Fn(
	Text: &str,

	Program: &Program<'_>,

	Relative: &str,
) -> Vec<Row::ConstantsRowRow> {
	let mut Table: BBTreeMap<String, String> = BBTreeMap::new();

	let mut Exported: Vec<(String, String, u32)> = Vec::new();

	for Each in &Program.body {
		let Is_Export = matches!(Each, Statement::ExportDeclaration(_));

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

			if Is_Export
				&& Decl.kind == VariableDeclarationKind::Const
				&& !Value.is_empty()
			{
				Exported.push((
					Ident.name.as_str().to_string(),
					Value,
					Init.span().start,
				));
			}
		}
	}

	if Exported.is_empty() {
		return Vec::new();
	}

	let Lines =
		crate::Fact::Analysis::Match::Extract::Index::ExtractIndexRow::New(
			Text,
		);

	Exported
		.into_iter()
		.map(|(Name, Value, Offset)| {
			Row::ConstantsRowRow {
				Name,

				Value,

				Family: Relative.to_string(),

				Origin: crate::Fact::Analysis::Match::Extract::Origin::Fn(
					&Lines, Relative, Offset,
				),
			}
		})
		.collect()
}

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::Oxc::{
	Ast::ast::{BindingPattern, Program, Statement, VariableDeclarationKind},
	GetSpan,
};
