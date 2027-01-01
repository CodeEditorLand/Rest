//! # Coordinate: the two offsets that are not the same number
//!
//! ## Contract
//!
//! - `SourceByteOffset::CoordinateSourceByteOffset`: a UTF-8 byte position in
//!   one source text.
//! - `UTF16Offset::CoordinateUTF16Offset`: a UTF-16 code-unit position in one
//!   source text.
//! - `UTF16ToByte::Fn(&str, UTF16Offset) -> Option<SourceByteOffset>`: converts
//!   a UTF-16 position to the byte position of the same code point.
//! - `ByteToUTF16::Fn(&str, SourceByteOffset) -> Option<UTF16Offset>`: converts
//!   a byte position to the UTF-16 position of the same code point.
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
//! - `UTF16ToByte` treats a position between the two units of a surrogate pair
//!   as inside the pair and returns `None`.
//!
//! Because: OXC reports byte spans while TypeScript and JavaScript strings
//! count UTF-16 code units, and two bare `u32` offsets are indistinguishable
//! without distinct types.

/// A UTF-8 byte position in one source text.
pub mod SourceByteOffset;

/// A UTF-16 code-unit position in one source text.
pub mod UTF16Offset;

/// Convert a UTF-16 position to the byte position of the same code point.
pub mod UTF16ToByte;

/// Convert a byte position to the UTF-16 position of the same code point.
pub mod ByteToUTF16;
