//! # CLI::Run::Build::Watch::Machine::Rows: the declared Watch transition rows
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Store::Lifecycle::Machine::Type>`: the pure transition table
//!   of the watch loop - `Idle` starts into `Watching`, a `Change` classifies
//!   into `Classified` (an `Ignore` returns to `Watching`), `Compile` enters
//!   `Compiling`, `Compiled` enters `Realizing`, `Realized` enters `Applying`
//!   and `Applied` returns to `Watching`; a `Fail` from any action enters
//!   `Failed`, `Retry` backs off to `Backoff` and `Resume` returns to
//!   `Watching`; `Stop` returns to `Idle`. Every row names a non-empty guard.
//! - `MUST` allow `Applying` only from `Realizing` via `Realized` (mechanism:
//!   the only transition whose `To` is `Applying` has `From` `Realizing`).
//!
//! ## Limits
//!
//! - Declaration only: the live loop (`Live.rs`) does not consult this table;
//!   watcher behaviour is unchanged.

/// The declared `Watch` transition rows.
pub fn Fn() -> Vec<Store::Lifecycle::Machine::Type> {

	{
		let Eliminated:&[(&str, &str, &str, &str)] = &[
			("Idle", "Start", "Watching", "Watch"),

			("Watching", "Change", "Classified", "Change"),

			("Classified", "Compile", "Compiling", "Classify"),

			("Classified", "Ignore", "Watching", "Classify"),

			("Compiling", "Compiled", "Realizing", "Compile"),

			("Compiling", "Fail", "Failed", "Compile"),

			("Realizing", "Realized", "Applying", "Realize"),

			("Realizing", "Fail", "Failed", "Realize"),

			("Applying", "Applied", "Watching", "Apply"),

			("Applying", "Fail", "Failed", "Apply"),

			("Failed", "Retry", "Backoff", "Retry"),

			("Backoff", "Resume", "Watching", "Retry"),

			("Watching", "Stop", "Idle", "Stop"),
		];

		Eliminated
	}
	.iter()
	.map(|(From, Event, To, Guard)| {
		Store::Lifecycle::Machine::Type {
			Machine:Name::Const.to_string(),

			From:(*From).to_string(),

			Event:(*Event).to_string(),

			To:(*To).to_string(),

			Guard:(*Guard).to_string(),
		}
	})
	.collect()
}

use super::Name;
