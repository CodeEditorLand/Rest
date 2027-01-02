//! # Rewrite::Shapes::Payload::Tests::Apply_Prepends_All_Entry_Payload_Once: `Apply` prepends every enabled payload in order to a workbench entry and a second run is `Satisfied`; centrally disabled payloads are left out

/// `Apply` prepends every enabled payload in order to a workbench entry and a
/// second run is `Satisfied`; centrally disabled payloads are left out.
#[test]
fn Apply_Prepends_All_Entry_Payload_Once() {
	let Module = "vs/code/browser/workbench/workbench.js";

	let Text = "export const workbench = 1;\n";

	let First = match Apply(Module, Text, false, false) {
		Some(Effect::Rewritten(Each)) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	let Enabled_Entries: Vec<&Entry> =
		Payload_Table.iter().filter(|Entry| Enabled(Entry.Name)).collect();

	assert!(!Enabled_Entries.is_empty());

	for Entry in &Enabled_Entries {
		assert!(
			First.contains(Entry.Marker),
			"missing marker {}",
			Entry.Marker
		);
	}

	for Entry in Payload_Table.iter().filter(|Entry| !Enabled(Entry.Name)) {
		assert!(
			!First.contains(Entry.Marker),
			"disabled payload {} must not be prepended",
			Entry.Name
		);
	}

	assert!(First.ends_with(Text));

	assert!(
		First.find(Enabled_Entries[0].Marker).unwrap()
			< First.find(Enabled_Entries[1].Marker).unwrap()
	);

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
