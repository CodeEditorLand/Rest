//! # Rewrite::Resource::TextAreaFocus: keep text-area focus tied to real DOM focus
//!
//! ## Contract
//!
//! - `Fn(Text: &str) -> Outcome`: replaces the compiled
//!   `TextAreaInput.isFocused()` body so it reconciles `_hasFocus` with
//!   `this._textArea.hasFocus()` before answering, and stamps `Marker` at the
//!   head of the module.
//! - `MUST` treat `Marker` as evidence of a prior rewrite and answer
//!   `AlreadyPresent` (mechanism: `Replace::Literal::Fn` marker check).
//! - Refuses text without the exact emitted method as `Absent`.
//!
//! ## Limits
//!
//! - The caller selects the module; the anchor is exact emitted text and the
//!   first occurrence wins.
//! - Only the text-area edit context is reconciled. The native EditContext path
//!   stays untouched because the product keeps `editContext` disabled.
//!
//! Because: a simple editor whose view is detached without a DOM blur (the
//! Extensions view search box when the sidebar switches away) keeps
//! `_hasFocus = true`. `ICodeEditorService.getFocusedCodeEditor()` then returns
//! that stale editor first, so `type`, `actions.find`,
//! `editor.action.toggleWordWrap` and the word-wrap context-key tracker run
//! against it instead of the active text editor.

/// The marker the text-area input module carries after this rewrite.
pub const Marker: &str = "/* __LAND_TEXTAREA_FOCUS_REFRESH__ */";

/// Reconcile `TextAreaInput.isFocused()` with the textarea's actual DOM focus.
pub fn Fn(Text: &str) -> Outcome {
	let Find =
		concat!("\tisFocused() {\n", "\t\treturn this._hasFocus;\n", "\t}\n",);

	let With = concat!(
		"\tisFocused() {\n",
		"\t\tconst focused = this._textArea.hasFocus();\n",
		"\t\tif (this._hasFocus !== focused) {\n",
		"\t\t\tthis._setHasFocus(focused);\n",
		"\t\t}\n",
		"\t\treturn this._hasFocus;\n",
		"\t}\n",
	);

	let Rules = [Rule { Find: Find.to_string(), With: With.to_string() }];

	match crate::Replace::Literal::Fn::Fn(Text, &Rules, Some(Marker)) {
		crate::Replace::Literal::Outcome::LiteralOutcomeEnum::Changed {
			Text: Each,
			..
		} => Outcome::Rewritten(Each),

		crate::Replace::Literal::Outcome::LiteralOutcomeEnum::Unchanged => {
			Outcome::AlreadyPresent
		},

		crate::Replace::Literal::Outcome::LiteralOutcomeEnum::Absent(_) => {
			Outcome::Absent
		},
	}
}

use crate::{
	Replace::Literal::Rule::LiteralRuleRow as Rule,
	Rewrite::Contract::Outcome::ContractOutcomeEnumType as Outcome,
};
