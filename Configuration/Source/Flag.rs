//! # Flag: a boolean build gate, read the one way
//!
//! ## What this is
//!
//! `Flag!("Clean")` answers whether a build was told to do something, from the
//! environment variable of that name.
//!
//! ## Why it exists
//!
//! The gates were read five times in two files under three conventions:
//! `std::env::var("Clean").as_deref() == Ok("true")` for two booleans, a
//! three-value `match` for `Product`, and `var_os` for `HOME`. A boolean
//! spelled out at each site is a convention with no owner, so the day one site
//! starts accepting `1` the others keep rejecting it and the build behaves
//! differently depending on which gate it asked about.
//!
//! `Clean` was also read twice in one function - once to print the gate state,
//! once to act on it. Two reads of one fact is the shape where a log and a
//! behaviour disagree; the caller now reads it once and uses the value twice.
//!
//! ## What it refuses
//!
//! - A truthy set: only the literal `true` enables a gate. `1`, `yes` and
//!   `TRUE` are off, so a typo disables a gate instead of silently enabling a
//!   destructive one.
//! - An absent-as-true reading: an unset variable is off, never a default.
//! - A non-boolean gate: `Product` is a closed set of three values and is read
//!   by `Server::Product`, not here - a boolean macro cannot refuse an unknown
//!   spelling.

/// Whether the named build gate is set to `true`.
#[macro_export]
macro_rules! Flag {
	($Name:expr) => {
		::std::env::var($Name).as_deref() == ::std::result::Result::Ok("true")
	};
}
