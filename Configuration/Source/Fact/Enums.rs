//! # Fact::Enums: the string-valued enum members the source declares
//!
//! ## Contract
//!
//! - `From(&Program) -> Vec<(String, String)>`: every `TSEnumDeclaration`
//!   member whose initializer is a string literal, as `(Enum.Member, value)`
//!   pairs in declaration order; numeric and computed members are skipped.
//! - `Scan(&[(&Path, &str)]) -> BBTreeMap<String, String>`: builds the
//!   cross-file enum table over candidate files' already-read text, parsing
//!   only text that mentions `enum ` and merging pairs with a later file
//!   winning on the same key.
//! - Refuses a member whose initializer is not a string literal, or whose name
//!   is neither an identifier nor a string literal, by skipping it (mechanism:
//!   `match`/`continue`).
//! - Refuses an unparseable file in `Scan` by contributing nothing (mechanism:
//!   diagnostics check); an unreadable file never reaches `Scan`, because the
//!   caller passes text only for files it read.
//!
//! ## Limits
//!
//! - `Scan` parses the supplied text itself and never touches the filesystem;
//!   the caller owns the single read.
//! - A file that mentions `enum ` is parsed here and again by `Collect::Fn`,
//!   because the cross-file table must be complete before any per-file
//!   collector runs and an OXC `Program` borrows its allocator, so the AST
//!   cannot cross that barrier without a larger refactor.
//! - Only string literal initializers are collected; no constant evaluation.
//!
//! Cohesive mechanism: `Collector`, `From` and `Scan` are one enum visitor -
//! `From` reads one program through the visitor and `Scan` builds the
//! cross-file table from it.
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

/// Build the enum table over the candidate files' already-read text: parses
/// only text that mentions `enum `, and merges every `Enum.Member -> value`
/// pair (a later file wins on the same key). Text that does not parse
/// contributes nothing.
pub fn Scan(
	Sources:&[(&std::path::Path, &str)],
) -> bbtree::unsync::BBTreeMap<String, String> {
	let mut Out:bbtree::unsync::BBTreeMap<String, String> =
		bbtree::unsync::BBTreeMap::new();

	for &(Path, Text) in Sources {
		if !Text.contains("enum ") {
			continue;
		}

		let Allocator = oxc_allocator::Allocator::default();

		let Parsed = oxc_parser::Parser::new(
			&Allocator,
			Text,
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
