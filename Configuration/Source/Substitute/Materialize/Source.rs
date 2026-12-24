//! # Substitute::Materialize::Source


/// The ESM text that replaces one upstream module.
pub fn Fn(Each:&Type::Substitution::Struct, Specifier:&str) -> String {
	let mut Text = String::new();

	for Export in Each.Exports.iter() {
		Text.push_str(
			(match Export.Replacement == Export.Original {
				true => {
					crate::Rewrite::Shapes::Program::Substitute::Substitute_Re_Export_Bare::Fn(
						&Export.Original,
						Specifier,
					)
				},

				false => {
					crate::Rewrite::Shapes::Program::Substitute::Substitute_Re_Export_Alias::Fn(
						&Export.Replacement,
						&Export.Original,
						Specifier,
					)
				},
			})
			.trim_end(),
		);

		Text.push('\n');
	}

	if Each.IncludeDefault {
		Text.push_str(
			crate::Rewrite::Shapes::Program::Substitute::Substitute_Re_Export_Default::Fn(Specifier)
				.trim_end(),
		);

		Text.push('\n');
	}

	Text
}

use bbtree::unsync::BBTreeSet;

use crate::Substitute::Type;
use crate::Substitute::Materialize::Specifier::Fn as Specifier;
