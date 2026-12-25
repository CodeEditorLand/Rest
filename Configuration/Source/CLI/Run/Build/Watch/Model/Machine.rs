//! # CLI::Run::Build::Watch::Machine: the declared Watch pipeline state machine
//!
//! ## Contract
//!
//! - `Name`: the machine name every transition row carries (`Watch`).
//! - `Rows() -> Vec<Store::Lifecycle::Machine::Type>`: the pure transition
//!   table of the watch loop - `Idle` starts into `Watching`, a `Change`
//!   classifies into `Classified` (an `Ignore` returns to `Watching`),
//!   `Compile` enters `Compiling`, `Compiled` enters `Realizing`, `Realized`
//!   enters `Applying` and `Applied` returns to `Watching`; a `Fail` from any
//!   action enters `Failed`, `Retry` backs off to `Backoff` and `Resume`
//!   returns to `Watching`; `Stop` returns to `Idle`. Every row names a
//!   non-empty guard.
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

pub mod Advance;

pub mod Name;

pub mod Rows;

pub mod States;
