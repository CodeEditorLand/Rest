//! # Strip: two removals that must not damage the surrounding source
//!
//! ## Contract
//!
//! - `CSS(<Text>, <FilePath>) -> Result<Option<String>, Vec<String>>`: rewrites
//!   every side-effect `.css` import into a runtime `window._LOAD_CSS_WORKER`
//!   call, computed from the import declaration's span of the program parsed
//!   through `Syntactic::TypeScript::Parse::File`; `Ok(None)` when there is no
//!   such import.
//! - `CSSInline(<Text>, <FilePath>, <Read>) -> Result<Option<String>,
//!   Vec<String>>`: the same rewrite, but inserts the stylesheet text inline as
//!   a `<style>` element when `<Read>` returns it, and falls back to the loader
//!   call when it returns `None`.
//! - `SourceMap(<Text>, <MapExists>) -> Option<String>`: removes a trailing
//!   `//# sourceMappingURL=` or `//@ sourceMappingURL=` line when `<MapExists>`
//!   is false; `None` when the comment is absent or the map exists.
//! - `MUST` leave an import with bindings alone (mechanism: the empty
//!   `specifiers` match).
//! - `MUST` return the parse diagnostics when the text has errors (mechanism:
//!   `Result<_, Vec<String>>`).
//! - `MUST NOT` re-read its own output: the edit is computed from the source it
//!   was parsed from and applied by `Patch::Fn`, which verifies the bytes at
//!   the span (mechanism: `Patch::Edit::Expected`).
//! - Refuses a span outside the source as `Err`, and a refused patch as `Err`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `SourceMap` is line-based: a comment is not a node, so only a trailing
//!   line beginning with the two spellings is recognised.
//! - `CSS` and `CSSInline` inspect top-level import declarations only; an
//!   import inside a block is not seen.
//! - `CSSInline` escapes the stylesheet into a single-quoted JavaScript string
//!   literal with `JSON`, which handles `"`, `\`, newline, carriage return and
//!   tab only.
//!
//! Implementation detail: `JSON` is the private string-literal escaper used
//! only by `CSSInline`.
//!
//! Because: both were regular expressions over emitted JavaScript, which had to
//! guess that a quoted `.css` string was an import and not a string in a call.

use oxc_allocator::Allocator;
use oxc_ast::ast::Statement;

use crate::Patch;

/// The compiled `Strip/Loader.ts` program: the runtime CSS loader call.
const Loader_Program:&str = crate::Rewrite::Script!("Strip/Loader");

/// The compiled `Strip/InlineStyle.ts` program: the inline `<style>`
/// insertion.
const Inline_Style_Program:&str = crate::Rewrite::Script!("Strip/InlineStyle");

/// Rewrite every side-effect CSS import into a runtime loader call.
///
/// Returns `None` when the module has no such import.
///
/// # Errors
///
/// Returns the parser diagnostics when the text does not parse, one message
/// when an import span lies outside the source, and the patch refusal when
/// `Patch::Fn` refuses the edit.
pub fn CSS(Text:&str, FilePath:&str) -> Result<Option<String>, Vec<String>> {
	// Most modules have no stylesheet import; skip the parser only when the
	// text can contain neither a `.css` specifier nor an import statement.
	if !Text.contains(".css") && !Text.contains("import") {
		return Ok(None);
	}

	let Allocator = Allocator::default();

	let Return = Syntactic::TypeScript::Parse::File(&Allocator, Text, FilePath);

	let Errors:Vec<String> = Syntactic::TypeScript::Parse::Diagnostics(&Return);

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

		match Declaration
			.specifiers
			.as_ref()
			.map(|Each| Each.is_empty())
			.unwrap_or(true)
			&& Source.ends_with(".css")
		{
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

			Replacement:Loader_Program
				.trim_end()
				.replace("__LAND_SOURCE__", &JSON(Source)),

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

	match Line.starts_with("//# sourceMappingURL=")
		|| Line.starts_with("//@ sourceMappingURL=")
	{
		true => Some(format!("{}\n", Trimmed[..Last].trim_end_matches('\n'))),

		false => None,
	}
}

/// Rewrite every side-effect CSS import into an inline `<style>` insertion.
///
/// `Read` resolves a module-relative specifier to the stylesheet's text. When
/// it returns `None` the import falls back to the runtime loader call, so a
/// partial copy does not break the build.
///
/// # Errors
///
/// Returns the parser diagnostics when the text does not parse, one message
/// when an import span lies outside the source, and the patch refusal when
/// `Patch::Fn` refuses the edit.
pub fn CSSInline(
	Text:&str,

	FilePath:&str,

	Read:&dyn Fn(&str) -> Option<String>,
) -> Result<Option<String>, Vec<String>> {
	// Most modules have no stylesheet import; skip the parser only when the
	// text can contain neither a `.css` specifier nor an import statement.
	if !Text.contains(".css") && !Text.contains("import") {
		return Ok(None);
	}

	let Allocator = Allocator::default();

	let Return = Syntactic::TypeScript::Parse::File(&Allocator, Text, FilePath);

	let Errors:Vec<String> = Syntactic::TypeScript::Parse::Diagnostics(&Return);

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

		match Declaration
			.specifiers
			.as_ref()
			.map(|Each| Each.is_empty())
			.unwrap_or(true)
			&& Source.ends_with(".css")
		{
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
			Replacement:match Read(Source) {
				Some(Stylesheet) => {
					Inline_Style_Program
						.trim_end()
						.replace("__LAND_STYLESHEET__", &JSON(&Stylesheet))
				},

				None => {
					Loader_Program
						.trim_end()
						.replace("__LAND_SOURCE__", &JSON(Source))
				},
			},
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
