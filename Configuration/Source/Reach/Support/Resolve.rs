//! # Reach::Support::Resolve: resolve a relative specifier against the importing file

/// Resolve a relative specifier against the importing file.
pub(in crate::Reach) fn Fn(
	From: &std::path::Path,

	Specifier: &str,
) -> Option<PathBuf> {
	if !Specifier.starts_with('.') {
		return None;
	}

	let Joined = From.parent()?.join(Specifier);

	let Normalised = Normalise(&Joined)?;

	match Normalised.extension().is_some() {
		true => Normalised.is_file().then_some(Normalised),

		false => {
			let WithJS = Normalised.with_extension("js");

			match WithJS.is_file() {
				true => Some(WithJS),

				false => {
					let Index = Normalised.join("index.js");

					Index.is_file().then_some(Index)
				},
			}
		},
	}
}

use std::path::PathBuf;

use super::Normalise::Fn as Normalise;
