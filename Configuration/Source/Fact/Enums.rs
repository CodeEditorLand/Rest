//! # Fact::Enums: the string-valued enum members the source declares
//!
//! ## Contract
//!
//! - `From(&Program) -> Vec<(String, String)>`: every `TSEnumDeclaration`
//!   member whose initializer is a string literal, as `(Enum.Member, value)`
//!   pairs in declaration order; numeric and computed members are skipped.
//! - `Scan(&[(PathBuf, String)]) -> BBTreeMap<String, String>`: builds the
//!   cross-file enum table over candidate files, parsing only files whose text
//!   mentions `enum ` and merging pairs with a later file winning on the same
//!   key.
//! - Refuses a member whose initializer is not a string literal, or whose name
//!   is neither an identifier nor a string literal, by skipping it (mechanism:
//!   `match`/`continue`).
//! - Refuses an unreadable or unparseable file in `Scan` by contributing
//!   nothing (mechanism: `let Ok`/diagnostics check).
//!
//! ## Limits
//!
//! - `Scan` reads the candidate paths itself and ignores the second tuple
//!   element.
//! - Only string literal initializers are collected; no constant evaluation.
//!
//! Because: channel ids and other keys are often written as enum members, and
//! the per-file matcher cannot resolve a cross-file enum on its own.

use oxc_ast::ast::{Expression, Program, TSEnumDeclaration, TSEnumMemberName};

use oxc_ast_visit::Visit;

/// Collects `(Enum.Member, value)` pairs from one parsed program.
struct Collector {

	Out:Vec<(String, String)>,
}

impl<'a> Visit<'a> for Collector {

	fn visit_ts_enum_declaration(&mut self, It:&TSEnumDeclaration<'a>) {
		let Enum_Name = It.id.name.as_str();

		for Member in &It.body.members {
			let Some(Expression::StringLiteral(Lit)) = &Member.initializer
			else {
				continue;
			};

			let Value = R!(Let_Some(Lit.value.as_str(), Value, {
				continue;
			}));

			let Name = match &Member.id {
				TSEnumMemberName::Identifier(Ident) => Ident.name.as_str(),

				TSEnumMemberName::String(Lit) => {
					R!(Take_Some_Or(Lit.value.as_str(), Each, continue))
				},

				_ => continue,
			};

			self.Out.push((format!("{Enum_Name}.{Name}"), Value.to_string()));
		}
	}
}

/// Collect the string-valued enum members of one parsed program as
/// `(Enum.Member, value)` pairs, in declaration order.
pub fn From<'a>(Program:&Program<'a>) -> Vec<(String, String)> {

	let mut Collector = Collector { Out:Vec::new() };

	Collector.visit_program(Program);

	Collector.Out
}

/// Build the enum table over the candidate files: reads each file, parses it
/// only when the text mentions `enum `, and merges every `Enum.Member ->
/// value` pair (a later file wins on the same key). A file that does not
/// parse or read contributes nothing.
pub fn Scan(
	Paths:&[(std::path::PathBuf, String)],
) -> bbtree::unsync::BBTreeMap<String, String> {

	let mut Out:bbtree::unsync::BBTreeMap<String, String> =
		bbtree::unsync::BBTreeMap::new();

	for (Path, _) in Paths {
		let Ok(Text) = std::fs::read_to_string(Path) else {
			continue;
		};

		if !Text.contains("enum ") {
			continue;
		}

		let Allocator = oxc_allocator::Allocator::default();

		let Parsed = oxc_parser::Parser::new(
			&Allocator,

			&Text,

			crate::Classify::SourceType::Fn(&Path.to_string_lossy()),
		)
		.parse();

		if !Parsed.diagnostics.is_empty() {
			continue;
		}

		for (Key, Value) in From(&Parsed.program) {
			Out.insert(Key, Value);
		}
	}

	Out
}
