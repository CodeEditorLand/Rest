//! # Test::Build::Extension::Catalog::Runner: the upstream extension test runner closure
//!
//! ## Contract
//!
//! - `Const`: the three runner files relative to Dependency.
//!
//! ## Limits
//!
//! - Literal list only; copying lives in `Stage::Carry`.

/// The upstream extension test runner closure, relative to `<Dependency>`.
pub const Const: &[&str] = &[
	"test/integration/electron/testrunner.d.ts",
	"test/integration/electron/testrunner.js",
	"test/package.json",
];
