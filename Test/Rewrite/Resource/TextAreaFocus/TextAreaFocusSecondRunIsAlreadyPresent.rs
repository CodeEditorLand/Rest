//! # Test::Rewrite::Resource::TextAreaFocus::TextAreaFocusSecondRunIsAlreadyPresent: a module that already carries the marker is left alone

/// A module that already carries the marker is left alone.
#[test]
pub fn Fn() {
	match Rewrite::Resource::TextAreaFocus::Fn(concat!(
		"/* __LAND_TEXTAREA_FOCUS_REFRESH__ */\n",
		"\tisFocused() {\n",
		"\t\treturn this._hasFocus;\n",
		"\t}\n",
	)) {
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::AlreadyPresent => {
		},

		Other => {
			Compositional::Panicked!(
				"expected AlreadyPresent, got {:?}",
				Other
			);
		},
	}
}

use LibraryRest::Rewrite;
