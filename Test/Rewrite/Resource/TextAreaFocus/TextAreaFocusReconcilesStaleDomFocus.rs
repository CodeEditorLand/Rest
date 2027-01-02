//! # Test::Rewrite::Resource::TextAreaFocus::TextAreaFocusReconcilesStaleDomFocus: the textarea input's `isFocused` reconciles `_hasFocus` with the DOM and stamps the marker

/// The textarea input's `isFocused` reconciles `_hasFocus` with the DOM and
/// stamps the marker.
#[test]
pub fn Fn() {
	match Rewrite::Resource::TextAreaFocus::Fn(concat!(
		"\tisFocused() {\n",
		"\t\treturn this._hasFocus;\n",
		"\t}\n",
		"\trefreshFocusState() {\n",
		"\t\tthis._setHasFocus(this._textArea.hasFocus());\n",
		"\t}\n",
	)) {
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(
			Each,
		) => {
			assert!(Each.contains("__LAND_TEXTAREA_FOCUS_REFRESH__"));

			assert!(
				Each.contains("const focused = this._textArea.hasFocus();")
			);

			assert!(Each.contains("if (this._hasFocus !== focused) {"));

			assert!(Each.contains("this._setHasFocus(focused);"));

			assert!(Each.contains("return this._hasFocus;"));

			assert!(
				!Each
					.contains("isFocused() {\n\t\treturn this._hasFocus;\n\t}")
			);

			assert!(Each.contains("refreshFocusState() {"));
		},

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	}
}

use LibraryRest::Rewrite;
