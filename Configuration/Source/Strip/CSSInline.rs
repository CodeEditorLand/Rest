//! # Strip::CSSInline: rewrite every side-effect CSS import into an inline `<style>` insertion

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
/// Returns the parser diagnostics when the text does not parse, the stylesheet
/// rewrite error when lightningcss refuses the URL rebase, and the edit
/// refusal when the shared validated patch engine refuses the rewrite.
pub fn Fn(
	Text: &str,

	FilePath: &str,

	Read: &dyn Fn(&str) -> Option<String>,
) -> Result<Option<String>, Vec<String>> {
	super::CSS_Import::Fn(Text, FilePath, &|Source| {
		Ok(match Read(Source) {
			Some(Stylesheet) => {
				// A `<style>` element resolves a relative `url(...)` against
				// the document, not the stylesheet's original directory. A
				// compiled tree module has a known directory under the
				// application root, so rebase the URL before the sheet loses
				// the location it was written for.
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

				Inline_Style_Program.trim_end().replace(
					"__LAND_STYLESHEET__",
					&Syntactic::TypeScript::Emit::String::Fn(&Stylesheet),
				)
			},

			None => {
				Loader_Program.trim_end().replace(
					"__LAND_SOURCE__",
					&Syntactic::TypeScript::Emit::String::Fn(Source),
				)
			},
		})
	})
}

use crate::Strip::{
	Inline_Style_Program::Const as Inline_Style_Program,
	Loader_Program::Const as Loader_Program,
};
