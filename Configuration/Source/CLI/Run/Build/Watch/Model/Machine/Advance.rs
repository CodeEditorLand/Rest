//! # CLI::Run::Build::Watch::Machine::Advance: the pure reducer
//!
//! ## Contract
//!
//! - `Fn(&str, &str) -> Result<String, String>`: the pure reducer over
//!   `Rows()`; an event with no row from `From` is refused by machine, state
//!   and event name.
//!
//! ## Limits
//!
//! - It consults the declared table only.

/// The state an event leads to from `From`, or a named refusal.
pub fn Fn(From:&str, Event:&str) -> Result<String, String> {

	Store::Lifecycle::Machine::Advance::Fn(
		&Rows::Fn(),

		Name::Const,

		From,

		Event,
	)
}

use super::{Name, Rows};
