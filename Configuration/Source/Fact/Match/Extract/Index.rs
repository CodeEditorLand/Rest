//! # Fact::Match::Extract::Index: the line index of one source text
//!
//! ## Contract
//!
//! - `Struct::New(<Text>) -> Struct`: records the byte offset of every line
//!   start in `<Text>` (line 1 starts at offset 0).
//! - `Struct::Line(<Offset>) -> u32`: the 1-based line holding `<Offset>`,
//!   clamped to the text length (mechanism: binary search over the starts).
//! - `MUST` answer the same line as counting `\n` bytes before the clamped
//!   offset, in O(log lines) rather than O(offset) (mechanism: `Starts`).
//!
//! ## Limits
//!
//! - Line breaks are `\n` only; a lone `\r` is not a line start.
//! - Does not keep the text; a caller that needs the bytes holds them.

/// The byte offset of every line start in one source text.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Offset of each line start, ascending; entry 0 is line 1 at offset 0.
	Starts:Vec<u32>,
}

impl Struct {

	/// Build the line index for `Text`.
	pub fn New(Text:&str) -> Self {
		let mut Starts:Vec<u32> = Vec::with_capacity(Text.len() / 32 + 1);

		Starts.push(0);

		for (Index, Byte) in Text.bytes().enumerate() {
			if Byte == b'\n' {
				Starts.push((Index + 1) as u32);
			}
		}

		Self { Starts }
	}

	/// The 1-based line of a byte offset, clamped to the text length.
	pub fn Line(&self, Offset:u32) -> u32 {
		match self.Starts.binary_search(&Offset) {
			Ok(Found) => (Found + 1) as u32,

			Err(Next) => Next as u32,
		}
	}
}
