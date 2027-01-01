//! # CLI::Path::Options: the walk options the default path reads
//!
//! ## Contract
//!
//! - `PathOptionsRow`: the walk options: excluded fragments, parallel flag,
//!   suffix pattern, root directory, output directory and path separator.
//! - `Struct::Fn(Root: &str, Pattern: &str, Exclude: &[String], Parallel: bool,
//!   Output: &str) -> Struct`: copies the parsed `Walk` arguments and takes
//!   `Separator` from `std::path::MAIN_SEPARATOR`.
//! - `MUST` return owned values (mechanism: `String`/`bool`/`char` fields).
//!
//! ## Limits
//!
//! - It reads only the values it is given; it never parses process arguments.

pub mod New;

/// The walk options: what to exclude, where to start, and what to match.
#[derive(Debug, Clone)]
pub struct PathOptionsRow {
	/// Path fragments a walk skips.
	pub Exclude: Vec<String>,

	/// Whether the entries are built in parallel.
	pub Parallel: bool,

	/// The suffix an entry must carry.
	pub Pattern: String,

	/// The directory the walk starts from.
	pub Root: String,

	/// The directory compiled files are written under.
	pub Output: String,

	/// The separator the walk splits a path on.
	pub Separator: char,
}
