//! # Layout: the path facts one run of this compiler reads and writes
//!
//! ## Contract
//!
//! - `RestLayoutRow`: the five path facts a run rests on - `Dependency`, `Target`,
//!   `Source`, `Out`, `Extension`.
//! - Declares `Default` (Rest's own product layout) and `Land` (the `land`
//!   verb's layout); this file owns no layout value itself.
//!
//! ## Limits
//!
//! - Nothing at this level: schema index; `Default` and `Land` own the layouts.
//! - Does not derive or validate a path: the fields are the facts, not the
//!   compositions, and every field is relative to the run's working directory.
//!
//! Schema index: `Layout` holds the `RestLayoutRow` value and declares the `Default`
//! and `Land` layouts.
//!
//! Because: a layout is one fact; a run that took the target tree from one
//! place and `out` from another would describe a tree that does not exist,
//! and a struct cannot be half-supplied.

pub mod Default;

pub mod Land;

/// The path facts one run rests on.
pub struct RestLayoutRow {

	/// The tree the run reads: upstream's editor checkout.
	pub Dependency: &'static str,

	/// The tree the run writes: the product it hands on.
	pub Target: &'static str,

	/// The directory a tree keeps its TypeScript in.
	pub Source: &'static str,

	/// The directory a tree keeps its compiled modules in.
	pub Out: &'static str,

	/// The directory an extension tree keeps its members in.
	pub Extension: &'static str,
}
