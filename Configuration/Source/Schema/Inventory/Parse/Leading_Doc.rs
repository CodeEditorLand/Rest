//! # Schema::Inventory::Parse::Leading_Doc: reads the raw JSDoc block immediately preceding one declaration offset
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Offset>) -> String`: returns the raw leading `/** ... */`
//!   JSDoc block immediately preceding byte `Offset` in `Text`, skipping only
//!   ASCII whitespace between the block close and `Offset`.
//! - Returns an empty string when no complete JSDoc block ends there.
//! - `MUST` return the exact source slice from `/**` through `*/` (no trimming
//!   or summary extraction; consumers own documentation shaping).
//!
//! ## Limits
//!
//! - Source slice only; offsets must be byte offsets into `Text` from the same
//!   OXC parse. Non-JSDoc comments between the doc block and the declaration
//!   return empty.

/// Reads the raw JSDoc block immediately preceding one declaration offset.
pub(crate) fn Fn(Text: &str, Offset: usize) -> String {
	let Bytes = Text.as_bytes();

	let mut Limit = Offset.min(Bytes.len());

	while Limit > 0 && Bytes[Limit - 1].is_ascii_whitespace() {
		Limit -= 1;
	}

	if Limit < 4 || !Text[..Limit].ends_with("*/") {
		return String::new();
	}

	let Head = &Text[..Limit - 2];

	let Some(Start) = Head.rfind("/**") else {
		return String::new();
	};

	if Start + 3 > Limit - 2 {
		return String::new();
	}

	if Text[Start + 3..Limit - 2].contains("*/") {
		return String::new();
	}

	Text[Start..Limit].to_string()
}
