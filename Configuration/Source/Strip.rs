//! # Strip: two removals that must not damage the surrounding source
//!
//! ## What this is
//!
//! `CSS` rewrites a side-effect CSS import into a runtime loader call, computed
//! from the import declaration's own span. `SourceMap` removes a trailing
//! `//# sourceMappingURL=` comment when the sibling map is absent.
//!
//! ## Why it exists
//!
//! Both were regular expressions over emitted JavaScript. The CSS one had to
//! guess that a quoted `.css` string was an import and not a string in a call;
//! the source-map one could only look at the end of the file. The import is a
//! node with a span, so the edit is computed from the node and applied to the
//! bytes it was read from - which is also why a changed upstream import is a
//! drift refusal instead of a silent miss.
//!
//! ## What it refuses
//!
//! - An import with bindings: `import * as x from "./a.css"` is not the
//!   side-effect form the loader call replaces, and is left alone.
//! - A source map comment whose sibling exists: the browser can fetch it, so
//!   removing the comment would only cost debuggability.
//! - A parse with errors: the diagnostics are returned.
//!
//! Implementation detail: `CSS` selects with OXC and realises with
//! `Patch::Fn`, so the replacement never re-reads its own output. `SourceMap`
//! is line-based because a comment is not a node.

use oxc_allocator::Allocator;
use oxc_ast::ast::Statement;
use oxc_parser::Parser;

use crate::Patch;

/// Rewrite every side-effect CSS import into a runtime loader call.
///
/// Returns `None` when the module has no such import.
pub fn CSS(Text:&str, FilePath:&str) -> Result<Option<String>, Vec<String>> {
	// Most modules have no stylesheet import; skip the parser entirely when
	// the text cannot contain one.
	if !Text.contains(".css") {
		return Ok(None);
	}

	let Allocator = Allocator::default();

	let Return = Parser::new(
		&Allocator,
		Text,
		crate::Classify::SourceType::Fn(FilePath),
	)
	.parse();

	let Errors:Vec<String> = R!(Texted_List(Return.diagnostics));

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Edits:Vec<Patch::Edit> = Vec::new();

	for Each in &Return.program.body {
		let Declaration = match Each {
			Statement::ImportDeclaration(Each) => Each,

			_ => {
				continue;
			},
		};

		let Source = Declaration.source.value.as_str().unwrap_or("");

		let SideEffect = Declaration
			.specifiers
			.as_ref()
			.map(|Each| Each.is_empty())
			.unwrap_or(true);

		match SideEffect && Source.ends_with(".css") {
			true => {},

			false => {
				continue;
			},
		}

		let Start = Declaration.span.start as usize;

		let End = Declaration.span.end as usize;

		let Expected = match Text.get(Start..End) {
			Some(Each) => Each.to_string(),

			None => {
				return Err(vec![format!(
					"import span {}..{} is outside the source",
					Start, End
				)]);
			},
		};

		Edits.push(Patch::Edit {
			End,

			Expected,

			Replacement:format!(
				"window._LOAD_CSS_WORKER?.(new \
				 URL(\"{}\",import.meta.url).pathname);",
				Source
			),

			Start,
		});
	}

	match Edits.is_empty() {
		true => Ok(None),

		false => {
			match Patch::Fn(Text, &Edits) {
				Ok(Each) => Ok(Some(Each)),

				Err(Cause) => Err(vec![format!("{:?}", Cause)]),
			}
		},
	}
}

/// Remove a trailing source-map comment when the sibling map is absent.
///
/// Returns `None` when the comment is absent or the map exists.
pub fn SourceMap(Text:&str, MapExists:bool) -> Option<String> {
	match MapExists {
		true => {
			return None;
		},

		false => {},
	}

	let Trimmed = Text.trim_end_matches('\n');

	let Last = Trimmed.rfind('\n').map(|Each| Each + 1).unwrap_or(0);

	let Line = &Trimmed[Last..];

	let Comment = Line.starts_with("//# sourceMappingURL=")
		|| Line.starts_with("//@ sourceMappingURL=");

	match Comment {
		true => Some(format!("{}\n", Trimmed[..Last].trim_end_matches('\n'))),

		false => None,
	}
}

/// Rewrite every side-effect CSS import into an inline `<style>` insertion.
///
/// `Read` resolves a module-relative specifier to the stylesheet's text. When
/// it returns `None` the import falls back to the runtime loader call, so a
/// partial copy does not break the build.
pub fn CSSInline(
	Text:&str,

	FilePath:&str,

	Read:&dyn Fn(&str) -> Option<String>,
) -> Result<Option<String>, Vec<String>> {
	// Most modules have no stylesheet import; skip the parser entirely when
	// the text cannot contain one.
	if !Text.contains(".css") {
		return Ok(None);
	}

	let Allocator = Allocator::default();

	let Return = Parser::new(
		&Allocator,
		Text,
		crate::Classify::SourceType::Fn(FilePath),
	)
	.parse();

	let Errors:Vec<String> = R!(Texted_List(Return.diagnostics));

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Edits:Vec<Patch::Edit> = Vec::new();

	for Each in &Return.program.body {
		let Declaration = match Each {
			Statement::ImportDeclaration(Each) => Each,

			_ => {
				continue;
			},
		};

		let Source = Declaration.source.value.as_str().unwrap_or("");

		let SideEffect = Declaration
			.specifiers
			.as_ref()
			.map(|Each| Each.is_empty())
			.unwrap_or(true);

		match SideEffect && Source.ends_with(".css") {
			true => {},

			false => {
				continue;
			},
		}

		let Start = Declaration.span.start as usize;

		let End = Declaration.span.end as usize;

		let Expected = match Text.get(Start..End) {
			Some(Each) => Each.to_string(),

			None => {
				return Err(vec![format!(
					"import span {}..{} is outside the source",
					Start, End
				)]);
			},
		};

		let Replacement = match Read(Source) {
			Some(Stylesheet) => {
				format!(
					"(function(){{const \
					 s=document.createElement('style');s.textContent={};\
					 document.head.appendChild(s);}})();",
					JSON(&Stylesheet)
				)
			},

			None => {
				format!(
					"window._LOAD_CSS_WORKER?.(new \
					 URL(\"{}\",import.meta.url).pathname);",
					Source
				)
			},
		};

		Edits.push(Patch::Edit { End, Expected, Replacement, Start });
	}

	match Edits.is_empty() {
		true => Ok(None),

		false => {
			match Patch::Fn(Text, &Edits) {
				Ok(Each) => Ok(Some(Each)),

				Err(Cause) => Err(vec![format!("{:?}", Cause)]),
			}
		},
	}
}

/// A JavaScript string literal for one stylesheet.
fn JSON(Text:&str) -> String {
	let mut Out = String::with_capacity(Text.len() + 2);

	Out.push('"');

	for Each in Text.chars() {
		let Code = Each as u32;

		match Code {
			34 => {
				Out.push('\\');

				Out.push('"');
			},

			92 => {
				Out.push('\\');

				Out.push('\\');
			},

			10 => {
				Out.push('\\');

				Out.push('n');
			},

			13 => {
				Out.push('\\');

				Out.push('r');
			},

			9 => {
				Out.push('\\');

				Out.push('t');
			},

			_ => Out.push(Each),
		}
	}

	Out.push('"');

	Out
}
