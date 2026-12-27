//! # Bundle::Workbench::Entry::Rewrite_Import: literal relative import
//!
//! ## Contract
//!
//! - `Fn(&str, &str) -> Result<String>`: replaces every computed dynamic
//!   import whose source argument is the identifier `workbenchUrl` with the
//!   same dynamic import whose source argument is the string literal
//!   `"<Target>"`.
//! - Handles `await import(workbenchUrl)`, `import(workbenchUrl)`, any
//!   whitespace or comments around the argument, and an options argument
//!   (`import(workbenchUrl, { with: ... })`), because the match is the OXC
//!   `ImportExpression` and only its `source` identifier span is edited.
//! - Refuses a source that does not parse, or one without a
//!   `import(workbenchUrl)` construction, as `Err` (mechanism: `bail!`).
//!
//! ## Limits
//!
//! - Only an identifier literally named `workbenchUrl` is matched; a member
//!   expression or a differently named binding is left alone. The check is
//!   syntactic, so a shadowed `workbenchUrl` is also rewritten (the historical
//!   behaviour).
//! - The identifier is replaced in place, so the entry's formatting, the
//!   surrounding `await`, the optional options argument and every other byte
//!   of the source are preserved.

/// Replace computed `workbenchUrl` dynamic imports with a literal relative
/// import.
pub(in crate::Bundle::Workbench) fn Fn(
	Text:&str,

	Target:&str,
) -> Result<String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Text,
		SourceType::mjs(),
	);

	let Errors:Vec<String> =
		Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

	if !Errors.is_empty() {
		bail!(
			"computed workbench import rewrite: entry does not parse: {}",
			Errors.join("; ")
		);
	}

	let mut Collector = Collector { Found:Vec::new() };

	Collector.visit_program(&Parsed.program);

	if Collector.Found.is_empty() {
		bail!("computed workbench import `workbenchUrl` was not found");
	}

	// The target is a relative module specifier; serialize it as a valid
	// JavaScript string literal rather than pasting it between quotes.
	let Literal = serde_json::to_string(Target)
		.unwrap_or_else(|_| format!("{Target:?}"));

	let mut Edits:Vec<Patch::Edit::Struct> = Vec::new();

	for (Start, End) in Collector.Found {
		let Some(Expected) = Text.get(Start..End) else {
			bail!(
				"computed workbench import `workbenchUrl` span is outside the \
				 source"
			);
		};

		Edits.push(Patch::Edit::Struct {
			End,

			Expected:Expected.to_string(),

			Replacement:Literal.clone(),

			Start,
		});
	}

	match Patch::Fn::Fn(Text, &Edits) {
		Ok(Next) => Ok(Next),

		Err(Cause) => {
			bail!(
				"computed workbench import rewrite was refused: {Cause:?}"
			);
		},
	}
}

/// Collects the identifier span of every `import(workbenchUrl)` source.
struct Collector {
	Found:Vec<(usize, usize)>,
}

impl<'a> Visit<'a> for Collector {
	fn visit_import_expression(
		&mut self,
		It:&oxc_ast::ast::ImportExpression<'a>,
	) {
		if let Expression::Identifier(Ident) = &It.source {
			if Ident.name.as_str() == "workbenchUrl" {
				let Span = Ident.span;

				self.Found
					.push((Span.start as usize, Span.end as usize));
			}
		}

		walk::walk_import_expression(self, It);
	}
}

use anyhow::{Result, bail};
use oxc_allocator::Allocator;
use oxc_ast::ast::{Expression, ImportExpression};
use oxc_ast_visit::{Visit, walk};
use oxc_span::SourceType;

use crate::Patch;

#[cfg(test)]
mod tests {
	use super::Fn;

	#[test]
	fn rewrites_exact_and_reformatted_computed_imports() {
		for Text in [
			"const result = await import(workbenchUrl);",
			"const result = await import( workbenchUrl );",
			"const result = await import(workbenchUrl );",
			"const result = import(workbenchUrl);",
			"const result = await import(/* webpackChunkName: \"wb\" */ workbenchUrl);",
			"const result = await import(workbenchUrl, { with: { type: \"json\" } });",
		] {
			let Next = Fn(Text, "../main.js").expect("rewritten");

			assert!(
				Next.contains("import(\"../main.js\")"),
				"{Text} -> {Next}"
			);

			assert!(!Next.contains("workbenchUrl"), "{Text} -> {Next}");
		}
	}

	#[test]
	fn preserves_await_and_options_argument() {
		let Next = Fn(
			"const result = await import(workbenchUrl, { with: { type: \"json\" } });",
			"../main.js",
		)
		.expect("rewritten");

		assert_eq!(
			Next,
			"const result = await import(\"../main.js\", { with: { type: \"json\" } });"
		);
	}

	#[test]
	fn rewrites_every_computed_import_and_ignores_text_decoys() {
		let Text = concat!(
			"const label = \"import(workbenchUrl)\";\n",
			"// import(workbenchUrl) in a comment\n",
			"const a = await import(workbenchUrl);\n",
			"const b = import(workbenchUrl);\n",
		);

		let Next = Fn(Text, "../main.js").expect("rewritten");

		assert_eq!(Next.matches("import(\"../main.js\")").count(), 2);

		assert!(
			Next.contains("const label = \"import(workbenchUrl)\";"),
			"a string decoy is not an import expression: {Next}"
		);

		assert!(
			Next.contains("// import(workbenchUrl) in a comment"),
			"a comment decoy is not an import expression: {Next}"
		);
	}

	#[test]
	fn missing_computed_import_is_refused() {
		assert!(
			Fn("const result = await import(otherUrl);", "../main.js").is_err()
		);

		assert!(
			Fn("const result = await import(\"workbenchUrl\");", "../main.js")
				.is_err(),
			"a string literal is not the computed identifier"
		);
	}

	#[test]
	fn unparseable_entry_is_refused() {
		assert!(Fn("const result = await import(", "../main.js").is_err());
	}
}
