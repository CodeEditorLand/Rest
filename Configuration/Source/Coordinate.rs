//! # Coordinate: the two offsets that are not the same number
//!
//! ## What this is
//!
//! `SourceByteOffset` (a UTF-8 byte position in a source text) and
//! `Utf16Offset` (a UTF-16 code-unit position, which is what TypeScript and
//! JavaScript strings count in). `Utf16ToByte` converts one to the other
//! against the text it belongs to, and refuses when the position is not a code
//! point boundary.
//!
//! ## Why it exists
//!
//! OXC reports byte spans; the TypeScript compiler and
//! `String.prototype.length` report UTF-16 code units. For ASCII they coincide,
//! which is why the mistake survives review: the first non-BMP character in a
//! file makes every later offset wrong by one per surrogate pair. Two `u32`s
//! cannot tell each other apart, so the types do.
//!
//! ## What it refuses
//!
//! - A conversion past the end of the text: `None`.
//! - A conversion that lands inside a surrogate pair: `None`, because that
//!   position has no byte offset.
//! - An implicit conversion: there is no `From<Utf16Offset> for
//!   SourceByteOffset`, only a function that needs the text.
//!
//! Implementation detail: the conversion walks the text once. Callers that
//! convert many offsets in one text should build a line index; this function is
//! the correctness reference that index is checked against.

/// A UTF-8 byte position in one source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct SourceByteOffset(pub u32);

/// A UTF-16 code-unit position in one source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Utf16Offset(pub u32);

/// Convert a UTF-16 position to the byte position of the same code point.
///
/// Returns `None` when the position is past the end of the text or falls
/// between the two units of a surrogate pair.
pub fn Utf16ToByte(Text:&str, At:Utf16Offset) -> Option<SourceByteOffset> {
	let mut Units:u32 = 0;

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

/// Convert a byte position to the UTF-16 position of the same code point.
///
/// Returns `None` when the position is past the end of the text or is not a
/// character boundary.
pub fn ByteToUtf16(Text:&str, At:SourceByteOffset) -> Option<Utf16Offset> {
	let Index = At.0 as usize;

	match Text.is_char_boundary(Index) {
		false => {
			return None;
		},

		true => {},
	}

	let Units:usize = Text[..Index].chars().map(|Each| Each.len_utf16()).sum();

	Some(Utf16Offset(Units as u32))
}
