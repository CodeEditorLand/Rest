//! # Test::Coordinate: UTF-16 and UTF-8 disagree exactly where it matters
//!
//! ## What this is
//!
//! `Coordinate::Utf16ToByte` and `ByteToUtf16` over ASCII, a BMP character, a
//! non-BMP character (two UTF-16 units, four UTF-8 bytes) and a position that
//! falls inside the surrogate pair.
//!
//! ## Why it exists
//!
//! On ASCII the two units coincide, so a converter that simply returns its
//! input passes every naive test. The non-BMP cases are the ones that catch it,
//! and `InsideASurrogatePairIsRefused` is the case that must not silently
//! round down.
//!
//! ## What it refuses
//!
//! - A round-trip on ASCII only: the interesting cases are non-BMP.
//! - An assertion that a bad position converts to something: it must be `None`.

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

use Rest::Coordinate;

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

#[test]
fn InsideASurrogatePairIsRefused() {
	assert_eq!(
		Coordinate::Utf16ToByte("😀x", Coordinate::Utf16Offset(1)),
		None
	);
}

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
