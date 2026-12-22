//! # Test::Patch: an edit is applied only to the bytes it was computed from
//!
//! ## Contract
//!
//! - Suite over `Patch::Fn(<Source>, <Edits>) -> Result<String, Refusal>`:
//!   replacements, insertions at both ends, CRLF text, an empty edit set and a
//!   multi-byte code point.
//! - `MUST` preserve bytes outside the spans: an unrelated edit leaves CRLF and
//!   neighbouring lines intact (mechanism: `assert_eq!` on the whole output).
//! - `MUST` refuse a reversed or out-of-range span as `Range`, a split code
//!   point as `Boundary`, overlapping spans as `Overlap`, two insertions at one
//!   point as `AmbiguousInsertion`, and bytes that differ from `Expected` as
//!   `Drift` (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - Does not exercise `Refusal::Capacity`.
//! - Uses byte offsets supplied by the test, not offsets computed from an AST.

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

use LibraryRest::Patch;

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

/// One declaration is replaced at its byte span.
#[test]
fn OneDeclarationIsRewritten() {
	assert_eq!(
		Patch::Fn(
			&"registerSingleton(Service, Old, Delayed);\n",
			&[Replace(27, 30, "Old", "New")],
		),
		Ok("registerSingleton(Service, New, Delayed);\n".to_string())
	);
}

/// CRLF line endings and neighbouring lines survive an edit.
#[test]
fn UnrelatedBytesArePreserved() {
	assert_eq!(
		Patch::Fn(
			&"// keep\r\nconst A = 1;\r\nconst B = 2;\r\n",
			&[Replace(33, 34, "2", "3")],
		),
		Ok("// keep\r\nconst A = 1;\r\nconst B = 3;\r\n".to_string())
	);
}

/// Two empty spans insert at the start and the end of the text.
#[test]
fn InsertionAtBothEnds() {
	assert_eq!(
		Patch::Fn(
			&"body",
			&[Replace(0, 0, "", "head;"), Replace(4, 4, "", ";tail")],
		),
		Ok("head;body;tail".to_string())
	);
}

/// A span whose end precedes its start is refused as `Range`.
#[test]
fn ReversedSpanIsRefused() {
	assert_eq!(
		Patch::Fn("abc", &[Replace(2, 1, "", "")]),
		Err(Patch::Refusal::Range)
	);
}

/// A span past the end of the source is refused as `Range`.
#[test]
fn SpanPastTheEndIsRefused() {
	assert_eq!(
		Patch::Fn("abc", &[Replace(0, 4, "abc", "")]),
		Err(Patch::Refusal::Range)
	);
}

/// A span that splits a multi-byte code point is refused as `Boundary`.
#[test]
fn SplitCodePointIsRefused() {
	// `é` is two bytes; offset 1 is inside the code point.

	assert_eq!(
		Patch::Fn(&"é", &[Replace(0, 1, "é", "e")]),
		Err(Patch::Refusal::Boundary)
	);
}

/// Two overlapping spans are refused as `Overlap`.
#[test]
fn OverlapIsRefused() {
	assert_eq!(
		Patch::Fn(
			"abcdef",
			&[Replace(0, 3, "abc", "x"), Replace(2, 4, "cd", "y")],
		),
		Err(Patch::Refusal::Overlap)
	);
}

/// Two insertions at the same point are refused as `AmbiguousInsertion`.
#[test]
fn TwoInsertionsAtOnePointAreRefused() {
	assert_eq!(
		Patch::Fn("body", &[Replace(2, 2, "", "A"), Replace(2, 2, "", "B")]),
		Err(Patch::Refusal::AmbiguousInsertion)
	);
}

/// A span whose bytes differ from `Expected` is refused as `Drift`.
#[test]
fn DriftedBytesAreRefused() {
	assert_eq!(
		Patch::Fn("const A = 1;", &[Replace(10, 11, "2", "3")]),
		Err(Patch::Refusal::Drift)
	);
}

/// An empty edit set returns the source unchanged.
#[test]
fn EmptyEditSetReturnsTheSource() {
	let Source = "unchanged";

	assert_eq!(Patch::Fn(&Source, &[]), Ok(Source.to_string()));
}
