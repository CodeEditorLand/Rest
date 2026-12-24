//! # Rewrite::Shapes::Payload::Apply::Collect

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Payload::Live::Entries::Fn as Entries;


/// Walk `Dir` collecting every `.css` and `.html` file.
pub(crate) fn Fn(Dir:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		if Path.is_dir() {
			Fn(&Path, Out);

			continue;
		}

		match Path.extension().and_then(|Each| Each.to_str()) {
			Some("css") | Some("html") => Out.push(Path),

			_ => {},
		}
	}
}
