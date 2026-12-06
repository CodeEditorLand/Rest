//! # CLI::Options: the walk options the default path reads
//!
//! ## What this is
//!
//! The four answers the walk needs: which path fragments to skip, where to
//! start, which suffix an entry carries, and whether the entries are built
//! in parallel, plus the separator a path is split on.
//!
//! ## Why it exists
//!
//! The surface is parsed once in `Command::Fn`; this turns the matches into
//! owned values so the walk never reads clap again and a caller can build
//! the same options in a test.
//!
//! ## What it refuses
//!
//! - A second parse of the process arguments.
//! - A space-separated exclude list: the flag is documented as
//!   comma-separated and is read that way.
//! - A borrowed value: every field is owned, so the options outlive the
//!   matches.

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
			Exclude:Matches
				.get_one::<String>("Exclude")
				.map(|Each| {
					Each.split(',')
						.map(|One| One.trim().to_string())
						.filter(|One| !One.is_empty())
						.collect()
				})
				.unwrap_or_default(),

			Parallel:Matches.get_flag("Parallel"),

			Pattern:Matches
				.get_one::<String>("Pattern")
				.cloned()
				.unwrap_or_else(|| ".ts".to_string()),

			Root:Matches
				.get_one::<String>("Root")
				.cloned()
				.unwrap_or_else(|| ".".to_string()),

			Separator:std::path::MAIN_SEPARATOR,
		}
	}
}
