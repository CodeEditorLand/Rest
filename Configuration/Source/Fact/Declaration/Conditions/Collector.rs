//! # Fact::Declaration::Conditions::Collector: collect condition sites from one program
//!
//! ## Contract
//!
//! - `ConditionsCollectorRow`: the source text and the condition rows collected
//!   so far.
//!
//! ## Limits
//!
//! - It is private to the `Conditions` module tree.

pub mod ImplVisit;

pub mod Push;

/// Collects condition sites from anywhere in a module.
pub(super) struct ConditionsCollectorRow<'a> {
	pub(super) Text: &'a str,

	pub(super) Out: Vec<Store::Contract::Condition::Type>,
}
