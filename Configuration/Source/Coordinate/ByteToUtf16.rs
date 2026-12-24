//! # Coordinate::ByteToUtf16: UTF-8 byte position to UTF-16 position

/// Convert a byte position to the UTF-16 position of the same code point.
///
/// Returns `None` when the position is past the end of the text or is not a
/// character boundary.
pub fn Fn(Text:&str, At:SourceByteOffset) -> Option<Utf16Offset> {
	let Index = At.0 as usize;

	match Text.is_char_boundary(Index) {
		false => {
			return None;
		},

		true => {},
	}

	Some(Utf16Offset({
		let Eliminated:usize =
			Text[..Index].chars().map(|Each| Each.len_utf16()).sum();

		Eliminated
	} as u32))
}

use super::SourceByteOffset::Struct as SourceByteOffset;
use super::Utf16Offset::Struct as Utf16Offset;
