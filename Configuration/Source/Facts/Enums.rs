//! # Facts::Enums: the string-valued enum members the source declares
//!
//! ## What this is
//!
//! `From(Program) -> Vec<(String, String)>`: every `TSEnumDeclaration` member
//! whose initializer is a string literal, as `(Enum.Member, value)` pairs
//! (`AgentHostIpcChannels.Logger` -> `logger`). Numeric and computed members
//! are skipped.
//!
//! ## Why it exists
//!
//! Channel ids and other keys are often written as enum members
//! (`registerChannel(AgentHostIpcChannels.Logger, ...)`), not string literals.
//! The per-file matcher cannot resolve a cross-file enum on its own; this
//! collector builds the enum table (`Scan`, a pre-pass over the candidate
//! files that parses only files mentioning `enum `) and the scan hands it to
//! the matcher (`Match::From_With`) so references resolve.
//!
//! ## What it refuses
//!
//! - A member whose initializer is not a string literal: skipped, never
//!   guessed.
//! - A member name that is neither an identifier nor a string literal (computed
//!   member): skipped.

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

			let Some(Value) = Lit.value.as_str() else {
				continue;
			};

			let Name = match &Member.id {
				TSEnumMemberName::Identifier(Ident) => Ident.name.as_str(),

				TSEnumMemberName::String(Lit) => {
					match Lit.value.as_str() {
						Some(Each) => Each,

						None => continue,
					}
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
) -> std::collections::HashMap<String, String> {
	let mut Out:std::collections::HashMap<String, String> =
		std::collections::HashMap::new();

	for (Path, _) in Paths {
		let Ok(Text) = std::fs::read_to_string(Path) else {
			continue;
		};

		if !Text.contains("enum ") {
			continue;
		}

		let Allocator = oxc_allocator::Allocator::default();

		let Kind = crate::Classify::SourceType::Fn(&Path.to_string_lossy());

		let Parsed = oxc_parser::Parser::new(&Allocator, &Text, Kind).parse();

		if !Parsed.diagnostics.is_empty() {
			continue;
		}

		for (Key, Value) in From(&Parsed.program) {
			Out.insert(Key, Value);
		}
	}

	Out
}
