//! # Fact::Upstream::RouteShell::Shape: the expression cells of one row call
//!
//! ## Contract
//!
//! - `Argument` holds `Literal` and `Routes`.
//! - `Boolean` reads a boolean cell; `Key` reads a property key name; `Text`
//!   reads a text cell; `Shapes` reads the catalog's id-to-shell map.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Argument;

pub mod Boolean;

pub mod Key;

pub mod Shapes;

pub mod Text;
