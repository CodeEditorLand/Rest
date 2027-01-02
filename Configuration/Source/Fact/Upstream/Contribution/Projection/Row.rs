//! # Fact::Upstream::Contribution::Projection::Row: the typed contribution projection rows
//!
//! ## Contract
//!
//! - Declares the row leaves: `Command`, `Menu`, `Keybinding`, `When_Clause`,
//!   `Configuration`, `View`, `Activation`, `Section` and `Route_Row`; each
//!   `Struct` holds the typed fields of one row.
//!
//! ## Limits
//!
//! - Data declarations only; folding, classification and rendering live in
//!   sibling leaves.

pub mod Activation;

pub mod Command;

pub mod Configuration;

pub mod Keybinding;

pub mod Menu;

pub mod Route_Row;

pub mod Section;

pub mod View;

pub mod When_Clause;
