//! # Rewrite::Shapes::Payload::Live::Entries: the payload table, in declared order, with live programs overlaid when the payload directory holds them

/// The payload table, in declared order, with live programs overlaid when the
/// payload directory holds them.
pub fn Fn() -> Vec<Entry> {
	let Live = Live_Dir();

	Payload_Table
		.iter()
		.filter(|Each| Enabled(Each.Name))
		.map(|Each| {
			let mut Program = Each.Program.clone();

			if let Some(Dir) = &Live {
				if let Ok(Text) =
					Hosted::Scan::File::Text(&Live_Path(Dir, Each.Name))
				{
					Program = Cow::Owned(Text.to_string());
				}
			}

			// `PartZIndex`'s injector carries the placeholder for its sibling
			// stylesheet asset. Inline the asset for both the embedded program
			// and a live injector template read above.
			if Each.Name == "PartZIndex" && Program.contains(Part_Z_Placeholder)
			{
				Program = Cow::Owned(Inline_Part_Z(&Program));
			}

			Entry {
				Name: Each.Name,

				Modules: Each.Modules,

				Marker: Each.Marker,

				Program,

				UI: Each.UI,
			}
		})
		.collect()
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::{
		Contract::Entry::ContractEntryRow as Entry,
		Entry::Part_Z::{
			Inline as Inline_Part_Z,
			Placeholder as Part_Z_Placeholder,
		},
		Live::{Live_Dir::Fn as Live_Dir, Live_Path::Fn as Live_Path},
		Table::Payload_Table::{Const as Payload_Table, Enabled},
	},
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
