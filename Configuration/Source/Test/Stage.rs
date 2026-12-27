//! # Test::Stage: compile, carry, harness and manifest leaves for test mode
//!
//! ## Contract
//!
//! - Declares the `Stage` children of `Test`: `Run`, `Compile`, `Harness`,
//!   `Manifest`, `Layer`, `Classify`, `Rewrite` and `Runtime`; each is read
//!   from `Test/Stage/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

#[path = "Stage/Run.rs"]
pub mod Run;

#[path = "Stage/Compile.rs"]
pub mod Compile;

#[path = "Stage/Harness.rs"]
pub mod Harness;

#[path = "Stage/Manifest.rs"]
pub mod Manifest;

#[path = "Stage/Layer.rs"]
pub mod Layer;

#[path = "Stage/Classify.rs"]
pub mod Classify;

#[path = "Stage/Rewrite.rs"]
pub mod Rewrite;

#[path = "Stage/Runtime.rs"]
pub mod Runtime;

#[cfg(test)]
#[path = "Stage/Tests/Tests.rs"]
mod Tests;
