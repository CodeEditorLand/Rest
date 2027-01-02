//! # Substitute::Materialize::Source: the ESM text that replaces one upstream module

/// The ESM text that replaces one upstream module.
pub fn Fn(
	Each: &Type::Substitution::TypeSubstitution,

	Specifier: &str,
) -> String {
	let mut Lines: Vec<String> = Vec::new();

	for Export in Each.Exports.iter() {
		Lines.push(
			match Export.Replacement == Export.Original {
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
			}
			.trim_end()
			.to_string(),
		);
	}

	if Each.IncludeDefault {
		Lines.push(
			crate::Rewrite::Shapes::Program::Substitute::Substitute_Re_Export_Default::Fn(Specifier)
				.trim_end()
				.to_string(),
		);
	}

	Hosted::Line::Block::Fn(&Lines)
}

use bbtree::unsync::BBTreeSet;

use crate::Substitute::{Materialize::Specifier::Fn as Specifier, Type};
