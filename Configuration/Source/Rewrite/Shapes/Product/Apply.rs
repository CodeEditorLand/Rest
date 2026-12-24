//! # Rewrite::Shapes::Product::Apply

use crate::Rewrite::Shapes::Product::Replacements::Const as Replacements;


/// Replace VS Code's product identity strings with Land's, or `None` when
/// nothing matched.
pub fn Fn(Text:&str) -> Option<String> {
	let mut Current = Text.to_string();

	let mut Changed = false;

	for (From, To) in Replacements {
		if Current.contains(From) {
			Current = Current.replace(From, To);

			Changed = true;
		}
	}

	match Changed {
		true => Some(Current),

		false => None,
	}
}
