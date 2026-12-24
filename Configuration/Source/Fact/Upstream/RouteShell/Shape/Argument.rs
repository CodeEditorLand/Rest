//! # Fact::Upstream::RouteShell::Shape::Argument: the argument cells of one row call
//!
//! ## Contract
//!
//! - `Literal` reads a string-literal argument.
//! - `Routes` reads the route-id array argument.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Literal;

pub mod Routes;
