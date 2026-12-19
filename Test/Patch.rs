//! # Test::Patch: an edit is applied only to the bytes it was computed from
//!
//! ## What this is
//!
//! The range arithmetic of `Patch::Fn`: replacements, insertions, CRLF and
//! multi-byte text, and each refusal.
//!
//! ## Why it exists
//!
//! A patch engine that trusts its spans silently corrupts a file the first
//! time upstream moves a byte; the damage is a plausible-looking module, not
//! an error. Every refusal below is a corruption that was made impossible.
//!
//! ## What it refuses
//!
//! - A test that only checks the happy path: each refusal kind is reached with
//!   its own input, and the bytes at the span are asserted to survive an
//!   unrelated edit.
//! - A byte offset confused with a character index: the multi-byte test uses
//!   `é`, whose second byte is not a boundary.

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

use Rest::Patch;

/// A replacement edit.
fn Replace(
	Start:usize,

	End:usize,

	Expected:&str,

	Replacement:&str,
) -> Patch::Edit {
	Patch::Edit {
		End,

		Expected:Expected.to_string(),

		Replacement:Replacement.to_string(),

		Start,
	}
}

#[test]
fn OneDeclarationIsRewritten() {
	let Outcome = Patch::Fn(
		&"registerSingleton(Service, Old, Delayed);\n",
		&[Replace(27, 30, "Old", "New")],
	);

	assert_eq!(
		Outcome,
		Ok("registerSingleton(Service, New, Delayed);\n".to_string())
	);
}

#[test]
fn UnrelatedBytesArePreserved() {
	let Outcome = Patch::Fn(
		&"// keep\r\nconst A = 1;\r\nconst B = 2;\r\n",
		&[Replace(33, 34, "2", "3")],
	);

	assert_eq!(
		Outcome,
		Ok("// keep\r\nconst A = 1;\r\nconst B = 3;\r\n".to_string())
	);
}

#[test]
fn InsertionAtBothEnds() {
	let Outcome = Patch::Fn(
		&"body",
		&[Replace(0, 0, "", "head;"), Replace(4, 4, "", ";tail")],
	);

	assert_eq!(Outcome, Ok("head;body;tail".to_string()));
}

#[test]
fn ReversedSpanIsRefused() {
	let Outcome = Patch::Fn("abc", &[Replace(2, 1, "", "")]);

	assert_eq!(Outcome, Err(Patch::Refusal::Range));
}

#[test]
fn SpanPastTheEndIsRefused() {
	let Outcome = Patch::Fn("abc", &[Replace(0, 4, "abc", "")]);

	assert_eq!(Outcome, Err(Patch::Refusal::Range));
}

#[test]
fn SplitCodePointIsRefused() {
	// `é` is two bytes; offset 1 is inside the code point.
	let Outcome = Patch::Fn(&"é", &[Replace(0, 1, "é", "e")]);

	assert_eq!(Outcome, Err(Patch::Refusal::Boundary));
}

#[test]
fn OverlapIsRefused() {
	let Outcome = Patch::Fn(
		"abcdef",
		&[Replace(0, 3, "abc", "x"), Replace(2, 4, "cd", "y")],
	);

	assert_eq!(Outcome, Err(Patch::Refusal::Overlap));
}

#[test]
fn TwoInsertionsAtOnePointAreRefused() {
	let Outcome =
		Patch::Fn("body", &[Replace(2, 2, "", "A"), Replace(2, 2, "", "B")]);

	assert_eq!(Outcome, Err(Patch::Refusal::AmbiguousInsertion));
}

#[test]
fn DriftedBytesAreRefused() {
	let Outcome = Patch::Fn("const A = 1;", &[Replace(10, 11, "2", "3")]);

	assert_eq!(Outcome, Err(Patch::Refusal::Drift));
}

#[test]
fn EmptyEditSetReturnsTheSource() {
	let Source = "unchanged";

	assert_eq!(Patch::Fn(&Source, &[]), Ok(Source.to_string()));
}
