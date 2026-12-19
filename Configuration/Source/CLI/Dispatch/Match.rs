//! # CLI::Dispatch::Match: the branch over the verbs
//!
//! ## Contract
//!
//! - `Fn(ArgMatches) -> anyhow::Result<()>`: dispatches one already-parsed
//!   surface to its verb module - `reach`, `explore`, `land`, `facts`, `model`,
//!   `server`, `artifact`, `compile`, `watch` - and the default walk
//!   (`Parallel` or `Sequential`).
//! - `MUST` dispatch `compile` and `watch` through `Dispatch::Options::Fn` so
//!   both verbs honour the same flags.
//! - Refuses a verb error by returning it; the default walk's `Parallel` error
//!   is mapped to an `anyhow::Error` (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It owns no verb body; it branches only on the parsed subcommand.
//! - The default walk's `Sequential` result is not returned as an error.

use clap::ArgMatches;

use crate::CLI::{Entry, Parallel, Sequential};
use super::{Artifact, Compile, Explore, Fact, Model, Reach, Server, Watch};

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
		return Fact::Fn();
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
