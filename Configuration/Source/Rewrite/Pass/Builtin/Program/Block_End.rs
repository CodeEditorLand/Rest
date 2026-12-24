//! # Rewrite::Pass::Builtin::Program::Block_End

use std::path::Path;
use std::path::PathBuf;


/// The exclusive end of the first braced block at or after `Start`.
pub(crate) fn Fn(Text:&str, Start:usize) -> Option<usize> {
	let Open = Start + Text[Start..].find('{')?;

	let mut Depth = 0usize;

	let mut End = None;

	for (Offset, Char) in Text[Open..].char_indices() {
		match Char {
			'{' => Depth += 1,

			'}' => {
				Depth = Depth.saturating_sub(1);

				if Depth == 0 {
					End = Some(Open + Offset + 1);

					break;
				}
			},

			_ => {},
		}
	}

	End
}
