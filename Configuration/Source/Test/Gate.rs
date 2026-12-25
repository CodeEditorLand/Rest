//! # Test::Gate: opt-in switches for upstream test staging
//!
//! ## Contract
//!
//! - Declares the `Gate` children of `Test`: `Enabled`, `Roots` and `Exclude`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

#[path = "Gate/Enabled.rs"]
pub mod Enabled;

#[path = "Gate/Roots.rs"]
pub mod Roots;

#[path = "Gate/Exclude.rs"]
pub mod Exclude;

#[cfg(test)]
#[path = "Gate/Tests/Tests.rs"]
mod Tests;
