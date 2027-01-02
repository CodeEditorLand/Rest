//! # Rewrite::Shapes::Webview::Apply::Apply_Element: strip the outer iframe's sandbox call in `webviewElement.js`

/// Strip the outer iframe's sandbox call in `webviewElement.js`.
pub(crate) fn Fn(Text: &str) -> Effect {
	match Patch_Sandbox_Element(Text) {
		Step::Skipped => Effect::Satisfied,

		Step::Applied(Next) => Effect::Rewritten(Next),

		Step::Refused(Reason) => Effect::Refused(Reason),
	}
}

use regex::Regex;

use crate::Rewrite::Shapes::Webview::{
	Apply::Patch_Sandbox_Element::Fn as Patch_Sandbox_Element,
	Contract::Effect::ContractEffectEnumType as Effect,
	ServiceWorker::Step::ServiceWorkerStepEnum as Step,
};
