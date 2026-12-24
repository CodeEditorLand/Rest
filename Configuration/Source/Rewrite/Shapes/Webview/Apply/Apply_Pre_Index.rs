//! # Rewrite::Shapes::Webview::Apply::Apply_Pre_Index

use regex::Regex;
use crate::Rewrite::Shapes::Webview::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Webview::Contract::Marker_Service_Worker::Const as Marker_Service_Worker;
use crate::Rewrite::Shapes::Webview::Contract::Marker_Sandbox::Const as Marker_Sandbox;
use crate::Rewrite::Shapes::Webview::Contract::Marker_Blob::Const as Marker_Blob;
use crate::Rewrite::Shapes::Webview::Contract::Marker_Csp::Const as Marker_Csp;
use crate::Rewrite::Shapes::Webview::Patch::Sandbox_Pre_Index_Pattern::Const as Sandbox_Pre_Index_Pattern;
use crate::Rewrite::Shapes::Webview::ServiceWorker::Step::Enum as Step;
use crate::Rewrite::Shapes::Webview::ServiceWorker::Patch_Service_Worker::Fn as Patch_Service_Worker;
use crate::Rewrite::Shapes::Webview::Apply::Patch_Sandbox::Fn as Patch_Sandbox;
use crate::Rewrite::Shapes::Webview::Apply::Patch_Blob::Fn as Patch_Blob;
use crate::Rewrite::Shapes::Webview::Apply::Patch_Csp::Fn as Patch_Csp;


/// Apply the four shell patches in order.
pub(crate) fn Fn(Text:&str) -> Effect {
	// A fully marked shell needs no anchor matching; the markers are the
	// evidence that every patch already ran.
	if Text.contains(Marker_Service_Worker)
		&& Text.contains(Marker_Sandbox)
		&& Text.contains(Marker_Blob)
		&& Text.contains(Marker_Csp)
	{
		return Effect::Satisfied;
	}

	let mut Current = Text.to_string();

	let mut Changed = false;

	match Patch_Service_Worker(&Current) {
		Step::Skipped => {},

		Step::Applied(Next) => {
			Current = Next;

			Changed = true;
		},

		Step::Refused(Reason) => {
			return Effect::Refused(Reason);
		},
	}

	match Patch_Sandbox(&Current, Sandbox_Pre_Index_Pattern, "pre/index.html") {
		Step::Skipped => {},

		Step::Applied(Next) => {
			Current = Next;

			Changed = true;
		},

		Step::Refused(Reason) => {
			return Effect::Refused(Reason);
		},
	}

	match Patch_Blob(&Current) {
		Step::Skipped => {},

		Step::Applied(Next) => {
			Current = Next;

			Changed = true;
		},

		Step::Refused(Reason) => {
			return Effect::Refused(Reason);
		},
	}

	match Patch_Csp(&Current) {
		Step::Skipped => {},

		Step::Applied(Next) => {
			Current = Next;

			Changed = true;
		},

		Step::Refused(Reason) => {
			return Effect::Refused(Reason);
		},
	}

	match Changed {
		true => Effect::Rewritten(Current),

		false => Effect::Satisfied,
	}
}
