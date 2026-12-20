//! # Patch: validated range edits on one source revision
//!
//! ## Contract
//!
//! - `Fn(Source: &str, Edits: &[Edit]) -> Result<String, Refusal>`: applies an
//!   ordered, non-overlapping set of byte-span edits to `<Source>` and returns
//!   the new text, or refuses the whole set.
//! - `Edit`: `Start`, `End`, `Expected` and `Replacement` for one span.
//! - `MUST` verify `Expected` matches the bytes at each span before replacing
//!   them (mechanism: `Source[Start..End] == Expected`).
//! - `MUST NOT` re-read an edit's own replacement as source (mechanism: output
//!   built from the original source between spans).
//! - Refuses a span outside the source or reversed as `Range`, a span that
//!   splits a UTF-8 code point as `Boundary`, overlapping spans as `Overlap`,
//!   two insertions at one point or an insertion touching a replacement as
//!   `AmbiguousInsertion`, bytes that differ from `Expected` as `Drift`, and a
//!   realised length that overflows as `Capacity` (mechanism:
//!   `Result`/`match`).
//!
//! ## Limits
//!
//! - Does not write to disk; the call is all-or-nothing and returns text only.
//! - Does not convert spans between OXC byte offsets and UTF-16 code units; the
//!   caller supplies byte spans.
//!
//! Because: most mutations change one declaration in a large emitted file;
//! `Expected` proves the edit landed on the bytes it was computed from.
//!
//! Implementation detail: the edits are sorted once, and the result is built
//! from the source between them, so an edit's own replacement is never
//! re-read as source. The call is all-or-nothing and writes nothing.

/// One validated range edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {

	/// The first byte of the span.
	pub Start:usize,

	/// The byte after the span.
	pub End:usize,

	/// The bytes the span must hold before the edit applies.
	pub Expected:String,

	/// The bytes that replace the span.
	pub Replacement:String,
}

/// Why a set of edits could not be applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {

	/// A span is reversed or outside the source.
	Range,

	/// A span does not fall on a UTF-8 code point boundary.
	Boundary,

	/// Two spans overlap.
	Overlap,

	/// Two insertions meet, or an insertion touches a replacement.
	AmbiguousInsertion,

	/// The bytes at a span are not the ones the edit was computed from.
	Drift,

	/// The realised length does not fit the platform's address space.
	Capacity,
}

/// Apply the edits to one source text, or refuse all of them.
///
/// # Errors
///
/// Returns `Refusal` when a span is out of range, split, overlapping,
/// ambiguous, drifted from `Expected`, or the realised length overflows.
pub fn Fn(Source:&str, Edits:&[Edit]) -> Result<String, Refusal> {

	let mut Sorted:Vec<&Edit> = Edits.iter().collect();

	Sorted.sort_by_key(|Each| (Each.Start, Each.End));

	// The output length is the source length plus each edit's delta. Compute it
	// before allocating: an expanding transformation must not reallocate, and a
	// sum that overflows must be refused rather than wrapped.
	let mut Length:usize = Source.len();

	for Each in &Sorted {
		match Each.End > Source.len() {
			true => {
				return Err(Refusal::Range);
			},

			false => {},
		}

		let Original =
			R!(Take_Some_Or(Each.End.checked_sub(Each.Start), Each, {
				return Err(Refusal::Range);
			}));

		Length = match Length
			.checked_sub(Original)
			.and_then(|Remaining| Remaining.checked_add(Each.Replacement.len()))

		{
			Some(Each) => Each,

			None => {
				return Err(Refusal::Capacity);
			},
		};
	}

	let mut Cursor = 0;

	let mut Previous:Option<&Edit> = None;

	let mut Result = String::with_capacity(Length);

	for Each in Sorted {
		match Each.Start > Each.End || Each.End > Source.len() {
			true => {
				return Err(Refusal::Range);
			},

			false => {},
		}

		match Source.is_char_boundary(Each.Start)

			&& Source.is_char_boundary(Each.End)

		{
			true => {},

			false => {
				return Err(Refusal::Boundary);
			},
		}

		match Each.Start < Cursor {
			true => {
				return Err(Refusal::Overlap);
			},

			false => {},
		}

		match Previous {
			Some(Before) => {
				match (Before.End == Each.Start)

					&& (Before.Start == Before.End || Each.Start == Each.End)

				{
					true => {
						return Err(Refusal::AmbiguousInsertion);
					},

					false => {},
				}
			},

			None => {},
		}

		match &Source[Each.Start..Each.End] == Each.Expected.as_str() {
			true => {},

			false => {
				return Err(Refusal::Drift);
			},
		}

		Result.push_str(&Source[Cursor..Each.Start]);

		Result.push_str(&Each.Replacement);

		Cursor = Each.End;

		Previous = Some(Each);
	}

	Result.push_str(&Source[Cursor..]);

	Ok(Result)
}
