//! # Fact::Upstream::Contribution::Projection::Test: the contribution projection unit tests
//!
//! ## Contract
//!
//! - Declares the test categories mirroring the projection: `Derive` (fold,
//!   classification, findings and contributes-section tests), `Render` (typed
//!   Rust/TypeScript renders and concurrent render parity), `Store` (fresh and
//!   stale artifact check) and `Support` (shared sample fact fixtures).
//! - Each test leaf owns one test function named `Fn`; fixtures are shared
//!   inline JSON and typed row samples.
//!
//! ## Limits
//!
//! - No file system is read except the temporary store the check test creates
//!   and removes; no test reads the pinned upstream checkout or a live store.

pub mod Derive;

pub mod Render;

pub mod Store;

pub mod Support;
