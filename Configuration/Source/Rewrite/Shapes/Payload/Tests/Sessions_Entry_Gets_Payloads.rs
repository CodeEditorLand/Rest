//! # Rewrite::Shapes::Payload::Tests::Sessions_Entry_Gets_Payloads: the Sessions desktop entry receives every enabled payload and a second run is `Satisfied`, so the sessions bundle variant boots the same

/// The Sessions desktop entry receives every enabled payload and a second run
/// is `Satisfied`, so the sessions bundle variant boots the same shell payloads
/// as the browser and Electron workbench entries.
#[test]
fn Sessions_Entry_Gets_Payloads() {
	let Module = "vs/sessions/electron-browser/sessions.js";

	let Text = "export const sessions = 1;\n";

	let First = match Apply(Module, Text, false, false) {
		Some(Effect::Rewritten(Each)) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	for Entry in Payload_Table.iter().filter(|Entry| Enabled(Entry.Name)) {
		assert!(
			First.contains(Entry.Marker),
			"missing marker {}",
			Entry.Marker
		);
	}

	assert!(First.ends_with(Text));

	assert_eq!(Apply(Module, &First, false, false), Some(Effect::Satisfied));
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::{
		Apply::Apply::Fn as Apply,
		Contract::Entry::ContractEntryRow as Entry,
		Table::Payload_Table::{Const as Payload_Table, Enabled},
	},
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
