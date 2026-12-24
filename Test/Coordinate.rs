//! # Test::Coordinate: UTF-16 and UTF-8 disagree exactly where it matters
//!
//! ## Contract
//!
//! - Suite over `Coordinate::Utf16ToByte::Fn` and `Coordinate::ByteToUtf16::Fn`: ASCII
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

#[path = "Coordinate/AsciiIsTheSameNumber.rs"]
pub mod AsciiIsTheSameNumber;
#[path = "Coordinate/BmpCharacterIsTwoBytesAndOneUnit.rs"]
pub mod BmpCharacterIsTwoBytesAndOneUnit;
#[path = "Coordinate/NonBmpCharacterIsFourBytesAndTwoUnits.rs"]
pub mod NonBmpCharacterIsFourBytesAndTwoUnits;
#[path = "Coordinate/InsideASurrogatePairIsRefused.rs"]
pub mod InsideASurrogatePairIsRefused;
#[path = "Coordinate/PastTheEndIsRefused.rs"]
pub mod PastTheEndIsRefused;
#[path = "Coordinate/EndOfTextIsTheLength.rs"]
pub mod EndOfTextIsTheLength;
