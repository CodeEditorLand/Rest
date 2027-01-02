//! # Policy::Schema::Test: TestStage policy tables: curated harness, fixture, package, compile, suite, carry and runner rows
//!
//! ## Contract
//!
//! - `HarnessFile`: harness files staged into <Out>/vs/land-test/.
//! - `Fixture`: one curated read-only upstream source fixture.
//! - `Package`: one upstream test-only package and the modules that need it.
//! - `Compile`: one upstream extension test compile root.
//! - `Suite`: one upstream extension-host test suite invocation.
//! - `Carry`: one verbatim extension fixture copied from <Dependency> to <Target>.
//! - `Runner`: one upstream extension test runner closure file.
//!
//! ## Limits
//!
//! - Each family declares its own `Kind`, `ImplKind`, `Preset` and `Containers` leaves.

pub mod Carry;

pub mod Compile;

pub mod Fixture;

pub mod HarnessFile;

pub mod Package;

pub mod Runner;

pub mod Suite;
