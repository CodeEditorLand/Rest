/// A module without the exact emitted `isFocused` method is refused.
#[test]
pub fn Fn() {

	match Rewrite::Resource::TextAreaFocus::Fn("const unrelated = true;\n") {
		Rewrite::Contract::Outcome::Enum::Absent => {},

		Other => {
			Compositional::Panicked!("expected Absent, got {:?}", Other);
		},
	}
}

use LibraryRest::Rewrite;
