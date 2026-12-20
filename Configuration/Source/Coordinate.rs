//! # Coordinate: the two offsets that are not the same number
//!
//! ## Contract
//!
//! - `SourceByteOffset`: a UTF-8 byte position in one source text.
//! - `Utf16Offset`: a UTF-16 code-unit position in one source text.
//! - `Utf16ToByte(&str, Utf16Offset) -> Option<SourceByteOffset>`: converts a
//!   UTF-16 position to the byte position of the same code point.
//! - `ByteToUtf16(&str, SourceByteOffset) -> Option<Utf16Offset>`: converts a
//!   byte position to the UTF-16 position of the same code point.
//! - `MUST NOT` convert implicitly between the two types: there is no `From`
//!   impl, and conversion needs the text (mechanism: type).
//! - Refuses a position past the end of the text, a byte position that is not a
//!   character boundary, and a UTF-16 position inside a surrogate pair with
//!   `None` (mechanism: `Option`/`match`).
//!
//! ## Limits
//!
//! - Each conversion walks the text; callers converting many offsets in one
//!   text should build a line index instead.
//! - `Utf16ToByte` treats a position between the two units of a surrogate pair
//!   as inside the pair and returns `None`.
//!
//! Because: OXC reports byte spans while TypeScript and JavaScript strings
//! count UTF-16 code units, and two bare `u32` offsets are indistinguishable
//! without distinct types.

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

	Some(Utf16Offset({
		let Eliminated:usize =
			Text[..Index].chars().map(|Each| Each.len_utf16()).sum();

		Eliminated
	} as u32))
}
