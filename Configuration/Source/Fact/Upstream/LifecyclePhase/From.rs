//! # Fact::Upstream::LifecyclePhase::From: the `LifecyclePhase` enum as rows
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program) -> Vec<Row>`: finds the top-level `LifecyclePhase`
//!   enum declaration and reflects its members in declaration order through
//!   `Rows::Fn`.
//! - Refuses a program with no such enum with an empty list (mechanism: loop
//!   fallthrough).
//!
//! ## Limits
//!
//! - Reads the first matching top-level declaration only; a nested enum or a
//!   second declaration with the same name is not visited.
//! - Only the literal enum name `LifecyclePhase` is recognised.

pub mod Enum;

pub mod Fn;
