//! # Rewrite::Shapes::Webview::Apply::Apply_Element

use regex::Regex;
use crate::Rewrite::Shapes::Webview::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Webview::Patch::Sandbox_Element_Pattern::Const as Sandbox_Element_Pattern;
use crate::Rewrite::Shapes::Webview::ServiceWorker::Step::Enum as Step;
use crate::Rewrite::Shapes::Webview::Apply::Patch_Sandbox::Fn as Patch_Sandbox;


/// Strip the outer iframe's sandbox call in `webviewElement.js`.
pub(crate) fn Fn(Text:&str) -> Effect {
	match Patch_Sandbox(Text, Sandbox_Element_Pattern, "webviewElement.js") {
		Step::Skipped => Effect::Satisfied,

		Step::Applied(Next) => Effect::Rewritten(Next),

		Step::Refused(Reason) => Effect::Refused(Reason),
	}
}
