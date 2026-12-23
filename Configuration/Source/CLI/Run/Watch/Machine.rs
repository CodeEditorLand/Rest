//! # CLI::Run::Watch::Machine: the declared Watch pipeline state machine
//!
//! ## Contract
//!
//! - `Name`: the machine name every transition row carries (`Watch`).
//! - `Rows() -> Vec<Store::Machine::Type>`: the pure transition table of the
//!   watch loop - `Idle` starts into `Watching`, a `Change` classifies into
//!   `Classified` (an `Ignore` returns to `Watching`), `Compile` enters
//!   `Compiling`, `Compiled` enters `Realizing`, `Realized` enters `Applying`
//!   and `Applied` returns to `Watching`; a `Fail` from any action enters
//!   `Failed`, `Retry` backs off to `Backoff` and `Resume` returns to
//!   `Watching`; `Stop` returns to `Idle`. Every row names a non-empty guard.
//! - `Advance(From, Event) -> Result<String, String>`: the pure reducer over
//!   `Rows()`; an event with no row from `From` is refused by machine, state
//!   and event name.
//! - `States() -> Vec<String>`: the sorted, deduplicated state set derived from
//!   `Rows()`.
//! - `MUST` allow `Applying` only from `Realizing` via `Realized`: no row jumps
//!   from `Classified` or `Compiling` to `Applying` (mechanism: the only
//!   transition whose `To` is `Applying` has `From` `Realizing`).
//!
//! ## Limits
//!
//! - Declaration only: the live loop (`Live.rs`) does not consult this table;
//!   watcher behaviour is unchanged.
//! - No persistence: the rows are built in memory and no store is opened.
//! - Backoff is a named state, not a timer; the caller owns any delay.

/// The machine name the rows carry.
pub const Name:&str = "Watch";

/// The declared `Watch` transition rows.
pub fn Rows() -> Vec<Store::Machine::Type> {
	let Table:&[(&str, &str, &str, &str)] = &[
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

	Table
		.iter()
		.map(|(From, Event, To, Guard)| {
			Store::Machine::Type {
				Machine:Name.to_string(),

				From:(*From).to_string(),

				Event:(*Event).to_string(),

				To:(*To).to_string(),

				Guard:(*Guard).to_string(),
			}
		})
		.collect()
}

/// The state an event leads to from `From`, or a named refusal.
pub fn Advance(From:&str, Event:&str) -> Result<String, String> {
	Store::Machine::Advance::Fn(&Rows(), Name, From, Event)
}

/// Every state of the machine, sorted and deduplicated.
pub fn States() -> Vec<String> { Store::Machine::States::Fn(&Rows(), Name) }
