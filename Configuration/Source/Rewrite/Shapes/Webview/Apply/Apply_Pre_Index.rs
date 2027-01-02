//! # Rewrite::Shapes::Webview::Apply::Apply_Pre_Index: apply the four shell patches in order

/// Apply the four shell patches in order.
pub(crate) fn Fn(Text: &str) -> Effect {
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

use regex::Regex;

use crate::Rewrite::Shapes::Webview::{
	Apply::{
		Patch_Blob::Fn as Patch_Blob,
		Patch_Csp::Fn as Patch_Csp,
		Patch_Sandbox::Fn as Patch_Sandbox,
	},
	Contract::{
		Effect::ContractEffectEnumType as Effect,
		Marker_Blob::Const as Marker_Blob,
		Marker_Csp::Const as Marker_Csp,
		Marker_Sandbox::Const as Marker_Sandbox,
		Marker_Service_Worker::Const as Marker_Service_Worker,
	},
	Patch::Sandbox_Pre_Index_Pattern::Const as Sandbox_Pre_Index_Pattern,
	ServiceWorker::{
		Patch_Service_Worker::Fn as Patch_Service_Worker,
		Step::ServiceWorkerStepEnum as Step,
	},
};
