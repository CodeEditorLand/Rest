//! # CLI::Command: the one clap parse
//!
//! ## What this is
//!
//! Parses the process arguments exactly once, against the surface
//! `CLI::Command::Surface::Fn` builds.
//!
//! ## Why it exists
//!
//! Parsing happens once, here, so the dispatcher cannot re-parse the process
//! arguments and two readers cannot disagree about what was asked.
//!
//! ## What it refuses
//!
//! - A second parse: `Fn` returns the matches, it never acts on them.
//! - A default subcommand: the absence of a verb is the walk, and that branch
//!   is explicit in `CLI::Dispatch::Match`.

use clap::ArgMatches;

pub mod Surface;

/// Parse the process arguments once.
pub fn Fn() -> ArgMatches { Surface::Fn().get_matches() }
