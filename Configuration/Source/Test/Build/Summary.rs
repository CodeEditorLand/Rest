//! # Test::Build::Summary: the typed outcome of one build-time upstream test import
//!
//! ## Contract
//!
//! - `Summary`: counts and content addresses returned by `Test::Build::Run::Fn`
//!   after a successful stage: `Tests`, `Helpers`, `Compiled`, `Carried`
//!   (fixtures carried verbatim), `Rewritten`, `Harness` (staged assets),
//!   `Modules` (manifest entries), `Fixtures` (runtime `src/` fixtures),
//!   `Packages` (staged test-only packages), `Unavailable` (modules whose
//!   test-only package was not staged), `Cached` (compile-cache hits), `Jobs`
//!   (bounded worker count), and the digests `Config_Digest`, `Plan_Digest`,
//!   `Defines_Digest`, `Artifact_Digest`, `Certificate_Digest`, plus the
//!   artifact/certificate paths relative to `<Out>`.
//! - Counts are observations for logging and tests; the authoritative inventory
//!   is `test-build.json`, the certificate is `test-build.certificate.json`,
//!   and `Test::Build::Check::Fn` re-verifies both read-only.
//!
//! ## Limits
//!
//! - `Jobs` and `Cached` are scheduling observations and are never part of the
//!   artifact or certificate digests.
//! - `Summary` is returned in memory only; it is not serialized into the
//!   staging tree.

/// Typed outcome of one `Test::Build::Run::Fn` pass.
pub struct Summary {
	/// Runnable test modules (compiled TypeScript + carried JavaScript tests).
	pub Tests: usize,

	/// Compiled helper modules (non-test TypeScript under test roots).
	pub Helpers: usize,

	/// Total runnable/helper modules (`Tests + Helpers`).
	pub Compiled: usize,

	/// Fixture/asset files carried verbatim.
	pub Carried: usize,

	/// Modules changed by the shared `Realize` pass.
	pub Rewritten: usize,

	/// Harness assets staged into `vs/land-test`.
	pub Harness: usize,

	/// Runnable modules listed in `manifest.json`.
	pub Modules: usize,

	/// Runtime `src/` fixture files staged.
	pub Fixtures: usize,

	/// Test-only package names staged under `test-runtime/node_modules`.
	pub Packages: usize,

	/// Manifest modules whose test-only package was not staged.
	pub Unavailable: usize,

	/// Upstream extension-host test suites staged.
	pub Extension_Suites: usize,

	/// Extension-host runnable test modules compiled and staged.
	pub Extension_Tests: usize,

	/// Extension-host helper modules compiled and staged.
	pub Extension_Helpers: usize,

	/// Extension-host generated CommonJS runtime helpers emitted.
	pub Extension_Generated: usize,

	/// Verbatim `vscode-api-tests` fixture files staged.
	pub Extension_Fixtures: usize,

	/// Verbatim upstream test runner files staged.
	pub Extension_Runner: usize,

	/// Modules served from the content-addressed compile cache.
	pub Cached: usize,

	/// Bounded worker count used by this pass.
	pub Jobs: usize,

	/// Content digest of the test compile config.
	pub Config_Digest: String,

	/// Content digest of the planned selection.
	pub Plan_Digest: String,

	/// Content digest of the active fold rules.
	pub Defines_Digest: String,

	/// Content address of `test-build.json`.
	pub Artifact_Digest: String,

	/// SHA-256 of `test-build.certificate.json`.
	pub Certificate_Digest: String,

	/// Artifact path relative to `<Out>`.
	pub Artifact_Path: String,

	/// Certificate path relative to `<Out>`.
	pub Certificate_Path: String,
}
