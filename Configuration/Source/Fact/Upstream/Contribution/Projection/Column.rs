//! # Fact::Upstream::Contribution::Projection::Column: the typed store column helpers
//!
//! ## Contract
//!
//! - Declares the column leaves: `Text`, `Flag`, `Unsigned`, `List` and
//!   `Indices`; each returns one `Store::Derived::Column::DerivedColumn`.
//!
//! ## Limits
//!
//! - Internal to `Rows`; wrapping only, no formatting or validation.

pub mod Flag;

pub mod Indices;

pub mod List;

pub mod Text;

pub mod Unsigned;
