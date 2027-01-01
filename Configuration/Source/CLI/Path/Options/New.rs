//! # CLI::Path::Options::New: build the walk options
//!
//! ## Contract
//!
//! - `Fn(Root, Pattern, Exclude, Parallel, Output) -> Struct`: copies the
//!   parsed `Walk` arguments and takes `Separator` from
//!   `std::path::MAIN_SEPARATOR`.
//! - `MUST` return owned values (mechanism: `String`/`bool`/`char` fields).
//!
//! ## Limits
//!
//! - It reads only the values it is given; it never parses process arguments.

impl PathOptionsRow {
	/// Build the walk options from the parsed `Walk` arguments.
	pub fn Fn(
		Root: &str,

		Pattern: &str,

		Exclude: &[String],

		Parallel: bool,

		Output: &str,
	) -> Self {
		Self {
			Exclude: Exclude
				.iter()
				.map(|Each| Each.trim().to_string())
				.filter(|Each| !Each.is_empty())
				.collect(),

			Parallel,

			Pattern: Pattern.to_string(),

			Output: Output.to_string(),

			Root: Root.to_string(),

			Separator: std::path::MAIN_SEPARATOR,
		}
	}
}

use super::PathOptionsRow;
