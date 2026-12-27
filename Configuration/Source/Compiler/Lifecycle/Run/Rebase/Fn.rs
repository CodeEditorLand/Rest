//! # Compiler::Lifecycle::Run::Rebase::Fn: rewrite relative import specifiers for a relocated output root
//!
//! ## Contract
//!
//! - `Fn(Text:&str, File:&str, Root:&str, Destination:&Path) -> String`:
//!   rewrites each relative import/export specifier that resolves outside the
//!   compiled input root so it resolves from `Destination` instead, while
//!   leaving specifiers inside the root unchanged because the output tree
//!   mirrors the input tree.
//! - `MUST` read specifiers from the OXC AST, never from a text regex.
//! - `MUST` leave unparseable text untouched so the compiler reports the parse
//!   error.
//!
//! ## Limits
//!
//! - Bare specifiers (`pkg`, `node:fs`) and absolute specifiers are never
//!   rewritten.
//! - Rewriting is textual replacement of the specifier literal inside the
//!   original text, so formatting and comments stay exactly as authored.

/// Rewrite relative specifiers that escape `Root` so they resolve from
/// `Destination`.
pub fn Fn(Text:&str, File:&str, Root:&str, Destination:&Path) -> String {
	let Allocator = Allocator::default();

	let Kind = crate::Classify::SourceType::Fn(File);

	let Return:ParserReturn =
		Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Text, Kind);

	let Errors:Vec<String> =
		Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

	if !Errors.is_empty() {
		return Text.to_string();
	}

	let mut Edits:Vec<(usize, usize, String)> = Vec::new();

	for Each in &Return.program.body {
		let Source = match Each {
			Statement::ImportDeclaration(Value) => Some(&Value.source),

			Statement::ExportAllDeclaration(Value) => Some(&Value.source),

			Statement::ExportFromDeclaration(Value) => Some(&Value.source),

			_ => None,
		};

		let Some(Literal) = Source else {
			continue;
		};

		let Some(Specifier) = Literal.value.as_str() else {
			continue;
		};

		if !Specifier.starts_with('.') {
			continue;
		}

		let Some(Rebased) =
			super::Rebased::Fn(Specifier, File, Root, Destination)
		else {
			continue;
		};

		if Rebased != Specifier {
			Edits.push((
				Literal.span.start as usize + 1,
				Literal.span.end as usize - 1,
				Rebased,
			));
		}
	}

	if Edits.is_empty() {
		return Text.to_string();
	}

	Edits.sort_by(|Left, Right| Right.0.cmp(&Left.0));

	let mut Out = Text.to_string();

	for (Start, End, Replacement) in Edits {
		if Start <= End && End <= Out.len() {
			Out.replace_range(Start..End, &Replacement);
		}
	}

	Out
}

use std::path::Path;

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::Statement;
use Syntactic::TypeScript::Oxc::Parser::ParserReturn;
