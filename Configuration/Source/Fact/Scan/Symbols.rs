//! # Fact::Scan::Symbols: per-file enum/const extraction for the pre-pass
//!
//! ## Contract
//!
//! - `ScanSymbols`: one file's extracted enum pairs and const pairs, plus how
//!   the extraction was obtained (`Cached`, `Parsed`, `Wrote`, `Error`).
//! - `Needs(<Text>) -> bool`: whether one file's text needs the symbol pre-pass
//!   (`enum ` or a quoted `const `); the per-file index stores this flag so a
//!   matching index entry skips the pre-pass for plain files.
//! - `Extract::Fn`: parses one file at most once (only when its text mentions
//!   `enum ` or a quoted `const `), reads the string-valued enum members and
//!   shaped string constants through the same `Enums::From`/`Consts::From`
//!   visitors the uncached pre-pass uses, and optionally reuses or stores the
//!   pairs in the per-file cache.
//! - `Extract::Read_Indexed`: reuses one file's cached symbol pairs from its
//!   content hash without reading the text; `None` when the record is missing
//!   or corrupt so the caller reads the text and parses it once.
//! - `MUST` produce the same pairs the sequential `Enums::Scan`/`Consts::Scan`
//!   produce for the file: nothing when the text lacks the trigger, nothing
//!   when the parse has diagnostics, declaration order otherwise.
//!
//! ## Limits
//!
//! - A file that mentions both `enum ` and a quoted `const ` is parsed once
//!   here (the uncached `Enums::Scan` + `Consts::Scan` parse it twice).
//! - Cache failures never fail extraction; `Error` is counted by the caller.

pub mod Extract;

/// One file's extracted enum and const pairs and how they were obtained.
#[derive(Clone, Debug, Default)]
pub struct ScanSymbols {
	/// `Enum.Member -> value` pairs in declaration order.
	pub Enums: Vec<(String, String)>,

	/// `NAME -> value` pairs in declaration order.
	pub Consts: Vec<(String, String)>,

	/// Whether the pairs came from the cache.
	pub Cached: bool,

	/// Whether the file was parsed for the pre-pass.
	pub Parsed: bool,

	/// Whether a new cache record was written.
	pub Wrote: bool,

	/// Whether writing the cache record failed (best effort).
	pub Error: bool,
}

/// Whether one file's text needs the symbol pre-pass: it mentions `enum ` or
/// a quoted `const `.
pub fn Needs(Text: &str) -> bool {
	Text.contains("enum ")
		|| (Text.contains("const ")
			&& (Text.contains('\'') || Text.contains('"')))
}
