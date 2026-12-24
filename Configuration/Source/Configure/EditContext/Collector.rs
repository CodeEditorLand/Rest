//! # Configure::EditContext::Collector: collect a registration's default argument
//!
//! ## Contract
//!
//! - `Struct`: collects the default argument of the named option registration -
//!   `Text`, `Property` and the `Found` edits.
//!
//! ## Limits
//!
//! - It is private to the `EditContext` module tree.

use super::Edit::Struct as Edit;

pub mod Argument;

pub mod ImplVisit;

/// Collects the default argument of the named option registration.
pub(super) struct Struct<'a> {
	pub(super) Text:&'a str,

	pub(super) Property:&'a str,

	pub(super) Found:Vec<Edit>,
}
