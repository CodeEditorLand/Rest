//! # Rewrite::Shapes::Payload::Tests::Gates_Skip_The_Right_Payload: `Disable` skips every payload; `DisableUIFixes` skips only the UI ones

/// `Disable` skips every payload; `DisableUIFixes` skips only the UI ones.
#[test]
fn Gates_Skip_The_Right_Payload() {
	let Module = "vs/code/electron-browser/workbench/workbench.js";

	assert_eq!(Apply(Module, "x", true, false), None);

	let Text = match Apply(Module, "x", false, true) {
		Some(Effect::Rewritten(Each)) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.contains(
		Store::Foundation::Vocabulary::Marker::Payload_WebView::Const
	));

	assert!(!Text.contains(
		Store::Foundation::Vocabulary::Marker::Payload_Lazy_Paint::Const
	));

	assert!(!Text.contains(
		Store::Foundation::Vocabulary::Marker::Payload_Eager_Idle::Const
	));
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Apply::Apply::Fn as Apply,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
