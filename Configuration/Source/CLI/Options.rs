//! # CLI::Options: the walk options the default path reads
//!
//! ## Contract
//!
//! - `Struct`: the walk options: excluded fragments, parallel flag, suffix
//!   pattern, root directory, output directory and path separator.
//! - `Struct::Fn(Root: &str, Pattern: &str, Exclude: &[String], Parallel: bool,
//!   Output: &str) -> Struct`: copies the parsed `Walk` arguments and takes
//!   `Separator` from `std::path::MAIN_SEPARATOR`.
//! - `MUST` return owned values (mechanism: `String`/`bool`/`char` fields).
//!
//! ## Limits
//!
//! - It reads only the values it is given; it never parses process arguments.

/// The walk options: what to exclude, where to start, and what to match.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Path fragments a walk skips.
	pub Exclude:Vec<String>,

	/// Whether the entries are built in parallel.
	pub Parallel:bool,

	/// The suffix an entry must carry.
	pub Pattern:String,

	/// The directory the walk starts from.
	pub Root:String,

	/// The directory compiled files are written under.
	pub Output:String,

	/// The separator the walk splits a path on.
	pub Separator:char,
}

impl Struct {
	/// Build the walk options from the parsed `Walk` arguments.
	pub fn Fn(
		Root:&str,

		Pattern:&str,

		Exclude:&[String],

		Parallel:bool,

		Output:&str,
	) -> Self {
		Self {
			Exclude:Exclude
				.iter()
				.map(|Each| Each.trim().to_string())
				.filter(|Each| !Each.is_empty())
				.collect(),

			Parallel,

			Pattern:Pattern.to_string(),

			Output:Output.to_string(),

			Root:Root.to_string(),

			Separator:std::path::MAIN_SEPARATOR,
		}
	}
}
