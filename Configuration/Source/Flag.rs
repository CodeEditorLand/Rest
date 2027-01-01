//! # Flag: a boolean build gate, read the one way
//!
//! ## Contract
//!
//! - `Flag!(<Name>) -> bool`: true only when the environment variable named
//!   `<Name>` is set to the literal `true`.
//! - `MUST` read the environment variable once per expansion through
//!   `Hosted::Environment::Read::String` (mechanism: single owner call in the
//!   macro).
//! - Refuses any other spelling as true: `1`, `yes`, `TRUE` and an unset
//!   variable are false (mechanism: equality against `Some("true")`).
//!
//! ## Limits
//!
//! - Does not parse non-boolean gates: `Product` is a closed set read by
//!   `Server::Gate::Product::Fn` through `Flavor::RestFlavor::Parse`, not here.
//! - Does not distinguish unset from any other non-`true` value.
//!
//! Because: a boolean spelled out at each site is a convention with no owner,
//! and two reads of one gate are how a log and a behaviour drift.

/// Whether the named build gate is set to `true`.
#[macro_export]
macro_rules! Flag {

	($Name:expr) => {
		::Hosted::Environment::Read::String($Name).as_deref()

			== ::std::option::Option::Some("true")
	};
}
