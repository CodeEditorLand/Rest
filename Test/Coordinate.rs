//! # Test::Coordinate: UTF-16 and UTF-8 disagree exactly where it matters
//!
//! ## Contract
//!
//! - Suite over `Coordinate::Utf16ToByte` and `Coordinate::ByteToUtf16`: ASCII
//!   offsets coincide, a BMP character is two UTF-8 bytes and one UTF-16 unit,
//!   a non-BMP character is four bytes and two units, and the end of the text
//!   converts to its length.
//! - Refuses a position inside a surrogate pair: `Utf16ToByte` returns `None`
//!   (mechanism: `Option`).
//! - Refuses a position past the end in either direction with `None`
//!   (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Tests one short fixture per case; it does not cover malformed UTF-8, line
//!   endings or every Unicode scalar value.
//! - Asserts only the conversion results; `Coordinate` owns the scanning.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use LibraryRest::Coordinate;

/// ASCII offsets convert to the same number in both directions.
#[test]
fn AsciiIsTheSameNumber() {
	assert_eq!(
		Coordinate::Utf16ToByte("abc", Coordinate::Utf16Offset(2)),
		Some(Coordinate::SourceByteOffset(2))
	);

	assert_eq!(
		Coordinate::ByteToUtf16("abc", Coordinate::SourceByteOffset(2)),
		Some(Coordinate::Utf16Offset(2))
	);
}

/// A BMP character counts as two UTF-8 bytes and one UTF-16 unit.
#[test]
fn BmpCharacterIsTwoBytesAndOneUnit() {
	// "é" is two UTF-8 bytes and one UTF-16 unit.
	assert_eq!(
		Coordinate::Utf16ToByte("éx", Coordinate::Utf16Offset(1)),
		Some(Coordinate::SourceByteOffset(2))
	);

	assert_eq!(
		Coordinate::ByteToUtf16("éx", Coordinate::SourceByteOffset(2)),
		Some(Coordinate::Utf16Offset(1))
	);
}

/// A non-BMP character counts as four UTF-8 bytes and two UTF-16 units.
#[test]
fn NonBmpCharacterIsFourBytesAndTwoUnits() {
	// "😀" is four UTF-8 bytes and two UTF-16 units.
	assert_eq!(
		Coordinate::Utf16ToByte("😀x", Coordinate::Utf16Offset(2)),
		Some(Coordinate::SourceByteOffset(4))
	);

	assert_eq!(
		Coordinate::ByteToUtf16("😀x", Coordinate::SourceByteOffset(4)),
		Some(Coordinate::Utf16Offset(2))
	);
}

/// A UTF-16 offset inside a surrogate pair converts to `None`.
#[test]
fn InsideASurrogatePairIsRefused() {
	assert_eq!(
		Coordinate::Utf16ToByte("😀x", Coordinate::Utf16Offset(1)),
		None
	);
}

/// An offset past the end of the text converts to `None` in both directions.
#[test]
fn PastTheEndIsRefused() {
	assert_eq!(
		Coordinate::Utf16ToByte("abc", Coordinate::Utf16Offset(4)),
		None
	);

	assert_eq!(
		Coordinate::ByteToUtf16("abc", Coordinate::SourceByteOffset(4)),
		None
	);
}

/// An offset equal to the end of the text converts to the text length.
#[test]
fn EndOfTextIsTheLength() {
	assert_eq!(
		Coordinate::Utf16ToByte("😀", Coordinate::Utf16Offset(2)),
		Some(Coordinate::SourceByteOffset(4))
	);

	assert_eq!(
		Coordinate::ByteToUtf16("😀", Coordinate::SourceByteOffset(4)),
		Some(Coordinate::Utf16Offset(2))
	);
}
