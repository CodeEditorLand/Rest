//! # Fact::Upstream::Contribution::Projection::Test::Render: typed artifact render and concurrency tests
//!
//! ## Contract
//!
//! - Declares the leaves: `Renders_Typed_Rust_And_TypeScript_With_Provenance`
//!   (typed Rust and TypeScript artifact shape, constants and provenance) and
//!   `Parallel_Render_Both_Matches_Sequential_Renders` (concurrent render
//!   parity).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one test.

pub mod Parallel_Render_Both_Matches_Sequential_Renders;

pub mod Renders_Typed_Rust_And_TypeScript_With_Provenance;
