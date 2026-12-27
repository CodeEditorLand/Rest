//! # Strip::CSS_Import: the one side-effect stylesheet import rewrite
//!
//! ## Contract
//!
//! - `Fn(Text, FilePath, Replacement) -> Result<Option<String>, Vec<String>>`:
//!   parses `Text` once through `Syntactic::TypeScript::Parse::File::Fn`,
//!   rewrites every top-level side-effect `.css` import declaration to the text
//!   `Replacement` produces for its specifier, and applies the edits through
//!   `Syntactic::TypeScript::Rewrite::Edits` (which derives the expected bytes
//!   and applies `Syntactic::Text::Patch`).
//! - Returns the parse diagnostics as `Err`, a refused edit as `Err`, and
//!   `Ok(None)` when there is no side-effect stylesheet import.
//!
//! ## Limits
//!
//! - Only top-level import declarations with no specifiers and a `.css`
//!   specifier are rewritten; an import inside a block or with bindings is left
//!   alone.

/// Rewrite every side-effect `.css` import using the caller's replacement.
pub(crate) fn Fn(
	Text:&str,

	FilePath:&str,

	Replacement:&dyn Fn(&str) -> Result<String, Vec<String>>,
) -> Result<Option<String>, Vec<String>> {
	// Most modules have no stylesheet import; skip the parser only when the
	// text can contain neither a `.css` specifier nor an import statement.
	if !Text.contains(".css") && !Text.contains("import") {
		return Ok(None);
	}

	let Allocator = Allocator::default();

	let Return =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, FilePath);

	let Errors:Vec<String> =
		Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

	if !Errors.is_empty() {
		return Err(Errors);
	}

	let mut Edits = Syntactic::TypeScript::Rewrite::Edits::Struct::New(Text);

	for Each in &Return.program.body {
		let Declaration = match Each {
			Statement::ImportDeclaration(Each) => Each,

			_ => {
				continue;
			},
		};

		let Source = Declaration.source.value.as_str().unwrap_or("");

		let Side_Effect = Declaration
			.specifiers
			.as_ref()
			.map(|Each| Each.is_empty())
			.unwrap_or(true);

		if !Side_Effect || !Source.ends_with(".css") {
			continue;
		}

		let Next = Replacement(Source)?;

		Edits
			.Replace(Declaration.span, Next)
			.map_err(|Each| vec![Each.to_string()])?;
	}

	if Edits.Items.is_empty() {
		return Ok(None);
	}

	match Edits.Apply() {
		Ok(Each) => Ok(Some(Each)),

		Err(Each) => Err(vec![Each.to_string()]),
	}
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::Statement;
