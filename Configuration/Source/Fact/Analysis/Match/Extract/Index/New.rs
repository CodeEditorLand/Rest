//! # Fact::Analysis::Match::Extract::Index::New: build the line index
//!
//! ## Contract
//!
//! - `New(<Text>) -> Struct`: records the byte offset of every line start in
//!   `<Text>` (line 1 starts at offset 0).
//! - `MUST` answer the same line as counting `\n` bytes before the clamped
//!   offset (mechanism: `Starts`).
//!
//! ## Limits
//!
//! - Line breaks are `\n` only; a lone `\r` is not a line start.

impl ExtractIndexRow {
	/// Build the line index for `Text`.
	pub fn New(Text: &str) -> Self {
		let mut Starts: Vec<u32> = Vec::with_capacity(Text.len() / 32 + 1);

		Starts.push(0);

		for (Index, Byte) in Text.bytes().enumerate() {
			if Byte == b'\n' {
				Starts.push((Index + 1) as u32);
			}
		}

		Self { Starts }
	}
}

use super::ExtractIndexRow;
