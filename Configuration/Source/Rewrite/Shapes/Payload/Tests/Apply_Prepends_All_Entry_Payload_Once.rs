//! # Rewrite::Shapes::Payload::Tests::Apply_Prepends_All_Entry_Payload_Once


	/// `Apply` prepends every payload in order to a workbench entry and a
	/// second run is `Satisfied`.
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

		for Entry in Payload_Table.iter() {
			assert!(
				First.contains(Entry.Marker),
				"missing marker {}",
				Entry.Marker
			);
		}

		assert!(First.ends_with(Text));

		assert!(
			First.find(Payload_Table[0].Marker).unwrap()
				< First.find(Payload_Table[1].Marker).unwrap()
		);

		assert_eq!(
			Apply(Module, &First, false, false),
			Some(Effect::Satisfied)
		);
	}

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Payload::Contract::Entry::Struct as Entry;
use crate::Rewrite::Shapes::Payload::Table::Payload_Table::Const as Payload_Table;
use crate::Rewrite::Shapes::Payload::Apply::Apply::Fn as Apply;
