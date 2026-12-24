//! # Rewrite::Shapes::Payload::Live::Entries

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Payload::Contract::Entry::Struct as Entry;
use crate::Rewrite::Shapes::Payload::Table::Payload_Table::Const as Payload_Table;
use crate::Rewrite::Shapes::Payload::Live::Live_Dir::Fn as Live_Dir;
use crate::Rewrite::Shapes::Payload::Live::Live_Path::Fn as Live_Path;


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
