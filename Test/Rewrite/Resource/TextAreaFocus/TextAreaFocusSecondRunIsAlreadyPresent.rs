/// A module that already carries the marker is left alone.
#[test]
pub fn Fn() {

	let Source = concat!(
		"/* __LAND_TEXTAREA_FOCUS_REFRESH__ */\n",

		"\tisFocused() {\n",

		"\t\treturn this._hasFocus;\n",

		"\t}\n",
	);

	match Rewrite::Resource::TextAreaFocus::Fn(Source) {
		Rewrite::Contract::Outcome::Enum::AlreadyPresent => {},

		Other => {
			Compositional::Panicked!(
				"expected AlreadyPresent, got {:?}",

				Other
			);
		},
	}
}

use LibraryRest::Rewrite;
