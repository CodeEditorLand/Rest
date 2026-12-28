//! # Rewrite::Shapes::Product::Apply

/// Replace VS Code's product identity strings with Land's, or `None` when
/// nothing matched.
pub fn Fn(Text:&str) -> Option<String> {

	let mut Current:Option<String> = None;

	for (From, To) in Replacements {
		let Haystack = Current.as_deref().unwrap_or(Text);

		if Haystack.contains(From) {
			Current = Some(Haystack.replace(From, To));
		}
	}

	Current
}

use crate::Rewrite::Shapes::Product::Replacements::Const as Replacements;
