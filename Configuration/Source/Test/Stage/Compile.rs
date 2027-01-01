//! # Test::Stage::Compile: the compatibility leaf over Test::Build::{Plan, Compile}
//!
//! ## Contract
//!
//! - `Compiled { Module, Source, Output, Test }` and `Report { Compiled,
//!   Carried }`: the stable compile-report shape consumed by `Stage::Manifest`,
//!   `Stage::Rewrite` and the focused stage tests. `Compiled` entries are the
//!   runnable/helper modules from `Test::Build::Compile::Report::Entries`
//!   projected to their four identity fields, in the same sorted source order.
//! - `Fn(<SourceRoot>, <Out>, <Roots>, <Exclude>, <Config>) ->
//!   anyhow::Result<Report>`: delegates to `Test::Build::Plan::Fn` (sorted
//!   discovery with source digests) and `Test::Build::Compile::Fn` (bounded
//!   parallel OXC compile under the derived test compile policy, content-
//!   addressed compile cache, fixture/JavaScript-test carry) and projects the
//!   rich report onto `Report`. The full provenance (source/output SHA-256,
//!   maps, artifact, certificate) lives in `Test::Build::*`; this leaf adds no
//!   second compile path.
//! - `Clean(<Out>, <Roots>, <Full>)`: delegates to
//!   `Test::Build::Compile::Clean` - stale test directories below `<Out>` are
//!   removed; product modules and the build cache are kept.
//! - Refuses any compile failure as `Err` naming each failing source (from
//!   `Test::Build::Compile::Fn`).
//!
//! ## Limits
//!
//! - This leaf keeps the legacy four-field `Compiled` for compatibility; new
//!   code should consume `Test::Build::Compile::Report` or
//!   `Test::Build::Artifact::Assembled` directly.
//! - `Report.Carried` counts verbatim fixture/asset files, including fixture
//!   `.tsx`/`.mts`/`.cts`; `Report.Compiled` never includes carried fixtures.
//! - `*.integrationTest.*` files remain excluded by `Test::Build::Plan`.

/// One compiled/carried module in the stable four-field shape.
pub struct Compiled {
	/// The module id (`vs/.../x.test`) when the source is `*.test.ts` (or a
	/// carried `*.test.js`), else `None`.
	pub Module: Option<String>,

	/// The source path relative to `<SourceRoot>` with `/` separators.
	pub Source: String,

	/// The output path relative to `<Out>` with `/` separators.
	pub Output: String,

	/// Whether this module is a runnable unit test, not a helper.
	pub Test: bool,
}

/// What one compile pass produced.
pub struct Report {
	/// Every emitted/carried runnable or helper module, sorted by source.
	pub Compiled: Vec<Compiled>,

	/// Number of verbatim fixture/asset files carried.
	pub Carried: usize,
}

/// Compile the selected test roots through the build-time OXC program.
pub fn Fn(
	Source_Root: &str,

	Out: &str,

	Roots: &[String],

	Exclude: &[&str],

	Config: &crate::Configuration::Request::Compiler::RequestCompilerRow,
) -> anyhow::Result<Report> {
	let Plan = crate::Test::Build::Plan::Fn(Source_Root, Roots, Exclude)?;

	let Rich =
		crate::Test::Build::Compile::Fn(Source_Root, Out, &Plan, Config)?;

	Ok(Report {
		Carried: Rich.Carried,

		Compiled: Rich
			.Entries
			.into_iter()
			.map(|Each| {
				Compiled {
					Module: Each.Module,

					Output: Each.Output,

					Source: Each.Source,

					Test: Each.Test,
				}
			})
			.collect(),
	})
}

/// Remove stale test outputs before a compile.
pub fn Clean(Out: &str, Roots: &[String], Full: bool) -> anyhow::Result<()> {
	crate::Test::Build::Compile::Clean(Out, Roots, Full)
}
