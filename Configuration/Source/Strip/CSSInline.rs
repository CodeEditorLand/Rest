//! # Strip::CSSInline

#[path = "CSSInline/Prefix.rs"]
pub mod Prefix;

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
pub fn Fn(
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

	let Return =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, FilePath);

	let Errors:Vec<String> =
		Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Edits:Vec<Patch::Edit::Struct> = Vec::new();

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

		Edits.push(Patch::Edit::Struct {
			End,
			Expected,
			Replacement:match Read(Source) {
				Some(Stylesheet) => {
					// A `<style>` element resolves a relative `url(...)`
					// against the document, not the stylesheet's original
					// directory. A compiled tree module has a known directory
					// under the application root, so rebase the URL before the
					// sheet loses the location it was written for.
					let Stylesheet = match Prefix::Fn(FilePath, Source) {
						Some(Base) if Stylesheet.contains("url(") => {
							match crate::Server::Stylesheet::Rewrite::Fn(
								&Stylesheet,

								&Base,
							) {
								Ok(Each) => Each,

								Err(Cause) => {
									return Err(vec![format!(
										"stylesheet `{Source}`: {Cause}"
									)]);
								},
							}
						},

						_ => Stylesheet,
					};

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
			match Patch::Fn::Fn(Text, &Edits) {
				Ok(Each) => Ok(Some(Each)),

				Err(Cause) => Err(vec![format!("{:?}", Cause)]),
			}
		},
	}
}

use oxc_allocator::Allocator;

use oxc_ast::ast::Statement;

use crate::{
	Patch,
	Strip::{
		Inline_Style_Program::Const as Inline_Style_Program,
		JSON::Fn as JSON,
		Loader_Program::Const as Loader_Program,
	},
};
