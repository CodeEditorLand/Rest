//! # CLI::Dispatch::Match: the branch over the verbs
//!
//! ## What this is
//!
//! Dispatches one already-parsed surface to the verb that owns it: each verb
//! has one module (`Reach`, `Facts`, `Model`, `Server`, `Artifact`,
//! `Compile`, `Watch`), and this file owns only the branch.
//!
//! ## Why it exists
//!
//! A probe can dispatch an argument vector without a process to read, which is
//! why the parse and the branch are separate addresses. Keeping the branch
//! free of verb bodies means a verb is one file, not one block in a growing
//! function.
//!
//! ## What it refuses
//!
//! - A second parse: the matches arrive already parsed.
//! - A silent fallback: a missing required value is a panic with a named
//!   message, and a failed compile returns the error to the caller.
//! - A flag one verb honours and the other drops: both build their options
//!   through `Dispatch::Options::Fn`.

use clap::ArgMatches;

use crate::CLI::{Entry, Parallel, Sequential};
use super::{Artifact, Compile, Explore, Facts, Model, Reach, Server, Watch};

/// Dispatch one already-parsed command surface.
pub async fn Fn(Matches:ArgMatches) -> anyhow::Result<()> {
	if Matches.subcommand_matches("reach").is_some() {
		return Reach::Fn();
	}

	if Matches.subcommand_matches("explore").is_some() {
		return Explore::Fn();
	}

	if Matches.subcommand_matches("land").is_some() {
		return crate::Land::Fn().await;
	}

	if Matches.subcommand_matches("facts").is_some() {
		return Facts::Fn();
	}

	if Matches.subcommand_matches("model").is_some() {
		return Model::Fn();
	}

	if Matches.subcommand_matches("server").is_some() {
		return Server::Fn().await;
	}

	match Matches.subcommand_matches("artifact") {
		Some(Sub) => {
			return Artifact::Fn(Sub.get_one::<String>("config"));
		},

		None => {},
	}

	match (
		Matches.subcommand_matches("compile"),
		Matches.subcommand_matches("watch"),
	) {
		(Some(Sub), _) => Compile::Fn(Sub).await,

		(None, Some(Sub)) => Watch::Fn(Sub).await,

		(None, None) => {
			let Options = crate::CLI::Options::Struct::Fn(&Matches);

			let Entry = Entry::Struct::Fn(&Options);

			match Entry.Parallel {
				true => {
					Parallel::Fn(Entry).await.map_err(anyhow::Error::msg)?;
				},

				false => {
					Sequential::Fn(Entry).await;
				},
			}

			Ok(())
		},
	}
}
