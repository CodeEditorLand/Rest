//! # Test::Build::Extension::Catalog::Suite: one upstream extension-host test suite invocation
//!
//! ## Contract
//!
//! - `Struct`: the suite row (`ID`, `Extension`, `Compile`, `Test_Prefix`, `Development_Path`, `Tests_Path`, `Workspace`).
//!
//! ## Limits
//!
//! - Data declaration only; launch argument composition lives in `Launch`.

/// One upstream extension-host test suite invocation.
#[derive(Clone, Copy)]
pub struct Struct {
	/// Stable suite id (`<extension>` or `<extension>/<folder>`).
	pub ID: &'static str,

	/// Extension directory name.
	pub Extension: &'static str,

	/// Compile root id this suite's tests are emitted under.
	pub Compile: &'static str,

	/// Folder below the compile output root that holds the tests, or empty for
	/// the whole compile root.
	pub Test_Prefix: &'static str,

	/// `--extensionDevelopmentPath` relative to `<Target>`.
	pub Development_Path: &'static str,

	/// `--extensionTestsPath` relative to `<Target>`.
	pub Tests_Path: &'static str,

	/// `--workspacePath` fixture relative to `<Target>`, or `None` for a
	/// temporary empty workspace created by the runner.
	pub Workspace: Option<&'static str>,
}
