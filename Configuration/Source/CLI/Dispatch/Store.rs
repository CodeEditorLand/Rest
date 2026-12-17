//! # CLI::Dispatch::Store: where the store is, read the one way
//!
//! ## What this is
//!
//! The store path every verb reads: `LAND_STORE` when set, `../../Target/
//! Knowledge.redb` otherwise.
//!
//! ## Why it exists
//!
//! Three verbs (`facts`, `model`, `server`) each carried their own copy of the
//! same default, one of them through the `R!`/`Or` macro and two through
//! `unwrap_or_else`. One function means a change to the default reaches all
//! three, and a verb cannot silently open a different store than its siblings.
//!
//! ## What it refuses
//!
//! - A second default: the fallback is stated once.
//! - An empty override: `LAND_STORE=""` is a value, not an absence.

/// The store path the verbs open.
pub fn Path() -> String {
	std::env::var("LAND_STORE")
		.unwrap_or_else(|_| String::from("../../Target/Knowledge.redb"))
}
