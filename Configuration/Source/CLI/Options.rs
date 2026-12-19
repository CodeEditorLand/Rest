//! # CLI::Options: the walk options the default path reads
//!
//! ## Contract
//!
//! - `Struct`: the walk options: excluded fragments, parallel flag, suffix
//!   pattern, root directory and path separator.
//! - `Struct::Fn(&ArgMatches) -> Struct`: reads `Exclude` (comma-separated,
//!   trimmed, empty fragments dropped), `Parallel`, `Pattern` (default `.ts`)
//!   and `Root` (default `.`), and takes `Separator` from
//!   `std::path::MAIN_SEPARATOR`.
//! - Refuses a space-separated exclude list: the flag is split on commas only
//!   (mechanism: `split(',')`).
//! - `MUST` return owned values (mechanism: `String`/`bool`/`char` fields).
//!
//! ## Limits
//!
//! - It reads only the passed `ArgMatches`; it never parses process arguments.

use clap::ArgMatches;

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

	/// The separator the walk splits a path on.
	pub Separator:char,
}

impl Struct {
	/// Read the walk options from the parsed surface.
	pub fn Fn(Matches:&ArgMatches) -> Self {
		Self {
			Exclude:R!(Matches
				.get_one::<String>("Exclude")
				.map(|Each| {
					Each.split(',')
						.map(|One| One.trim().to_string())
						.filter(|One| !One.is_empty())
						.collect()
				})
				|> Default),

			Parallel:Matches.get_flag("Parallel"),

			Pattern:R!(Matches
				.get_one::<String>("Pattern")
				.cloned()
				|> Or(".ts".to_string())),

			Root:R!(Matches
				.get_one::<String>("Root")
				.cloned()
				|> Or(".".to_string())),

			Separator:std::path::MAIN_SEPARATOR,
		}
	}
}
