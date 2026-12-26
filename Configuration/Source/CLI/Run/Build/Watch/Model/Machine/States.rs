//! # CLI::Run::Build::Watch::Machine::States: the sorted state set
//!
//! ## Contract
//!
//! - `Fn() -> Vec<String>`: the sorted, deduplicated state set derived from
//!   `Rows()`.
//!
//! ## Limits
//!
//! - It derives from the declared table only.

/// Every state of the machine, sorted and deduplicated.
pub fn Fn() -> Vec<String> {

	Store::Lifecycle::Machine::States::Fn(&Rows::Fn(), Name::Const)
}

use super::{Name, Rows};
