//! # Coordinate::UTF16ToByte: UTF-16 position to UTF-8 byte position

/// Convert a UTF-16 position to the byte position of the same code point.
///
/// Returns `None` when the position is past the end of the text or falls
/// between the two units of a surrogate pair.
pub fn Fn(Text: &str, At: UTF16Offset) -> Option<SourceByteOffset> {
	let mut Units: u32 = 0;

	for (Byte, Character) in Text.char_indices() {
		match Units == At.0 {
			true => {
				return Some(SourceByteOffset(Byte as u32));
			},

			false => {},
		}

		Units += Character.len_utf16() as u32;

		match Units > At.0 {
			true => {
				// The position landed inside a surrogate pair.
				return None;
			},

			false => {},
		}
	}

	match Units == At.0 {
		true => Some(SourceByteOffset(Text.len() as u32)),

		false => None,
	}
}

use super::{
	SourceByteOffset::CoordinateSourceByteOffset as SourceByteOffset,
	UTF16Offset::CoordinateUTF16Offset as UTF16Offset,
};
