//! # Rewrite::Shapes::Payload::Live::Entries

/// The payload table, in declared order, with live programs overlaid when the
/// payload directory holds them.
pub fn Fn() -> Vec<Entry> {

	let Live = Live_Dir();

	Payload_Table
		.iter()
		.map(|Each| {
			let mut Program = Each.Program.clone();

			if let Some(Dir) = &Live {
				if let Ok(Text) =
					std::fs::read_to_string(Live_Path(Dir, Each.Name))

				{
					Program = Cow::Owned(Text);
				}
			}

			Entry {
				Name:Each.Name,

				Modules:Each.Modules,

				Marker:Each.Marker,

				Program,

				UI:Each.UI,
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
		Contract::Entry::Struct as Entry,
		Live::{Live_Dir::Fn as Live_Dir, Live_Path::Fn as Live_Path},
		Table::Payload_Table::Const as Payload_Table,
	},
	Program::Contract::Effect::Enum as Effect,
};
