//! # Exclude::BuiltIn: the typed shipping decision for each omitted upstream built-in
//!
//! ## Contract
//!
//! - `Decision`: why an upstream built-in is not part of the product
//!   inventory: `TestOnly` (upstream test-harness-only, excluded from the
//!   product tree and staged only by an opt-in `TestStage` build), `Blocked`
//!   (omitted until the named runtime dependency closure is installed) or
//!   `Proprietary` (upstream's bundled proprietary build the product does not
//!   ship).
//! - `Entry`: one omitted upstream extension directory with its `Decision`,
//!   the `Capability` it would add (`accounts`, `chat`, `test`) and the
//!   `Reason`.
//! - `Entries`: every omitted upstream built-in directory, sorted by
//!   directory; `Patterns`: the `/extensions/<Directory>` path patterns for
//!   the same rows, emitted by the one `Declare!` table so the Rest `BuiltIn`
//!   exclusion family and the typed decisions cannot drift.
//! - `MUST` cover every upstream directory the product withholds from the
//!   product tree: `Exclude::Family` reads only `Patterns`, and the copy
//!   filter (`Artifact::Server::Candidate::Excluded`), the extension catalog,
//!   runtime package placement and `Maintain::CodegenProduct` proposal grants
//!   read that family.
//!
//! ## Limits
//!
//! - Lists only omitted built-ins; an upstream directory not named here is
//!   shipped when its manifest exists (the catalog and manifest scan own that
//!   check).
//! - `vscode-test-resolver` is not excluded from the product tree: it is
//!   staged and withheld from the product inventory by
//!   `Common::Probe::ExtensionScan::Deny::TestOnlyExtensions` until the `Test`
//!   switch admits it. Do not add it here: every `Entries` row is a
//!   product-tree omission, so naming it would remove its staging and deny the
//!   `Test` switch admission; the shipping-policy projection reads both this
//!   table and the `TestOnlyExtensions` policy so the withheld row still has a
//!   typed disable decision.
//! - Does not install or verify dependency closures; `Blocked` records the
//!   missing closure and the Rest tests check the remaining blocked rows stay
//!   absent until a follow-up task installs the named closure. Restored
//!   built-ins (for example `github-authentication` and
//!   `microsoft-authentication`) have no row here and ship.
//! - `tunnel-forwarding` stays `Blocked`: upstream `extensions/tunnel-forwarding`
//!   spawns the `code-tunnel`/`code-tunnel-insiders` binary from `appRoot/bin`
//!   (the upstream `cli/` tree, not built or staged by the product) after
//!   `vscode.authentication.getSession('github', ['user:email', 'read:org'])`.
//!   It ships only when that CLI binary is built and staged and a GitHub
//!   authentication owner serves the session; the shipping-policy projection
//!   reads this row as the owned disable for capability `remote`, and the
//!   workbench's stock `workspace.registerTunnelProvider`/`env.asExternalUri`
//!   path does not need it.
//!
//! Because: the product omissions were bare path patterns with the reasons in
//! comments; one typed table makes each omission a reviewable product
//! decision (ship, test-only, blocked, proprietary) that the exclusion family
//! derives from instead of a second list.

/// Why an upstream built-in is omitted from the product inventory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {

	/// Upstream test-harness-only extension; excluded from the product tree.
	TestOnly,

	/// Omitted until the named runtime dependency closure is installed.
	Blocked { Dependency:&'static str },

	/// Upstream's proprietary bundled build the product does not ship.
	Proprietary,
}

/// One omitted upstream built-in directory with its product decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {

	/// Upstream `extensions/<Directory>` name.
	pub Directory:&'static str,

	/// Why the product omits the directory.
	pub Decision:Decision,

	/// Capability the extension would add (`accounts`, `chat`, `test`).
	pub Capability:&'static str,

	/// Short reason naming the concrete blocker or product choice.
	pub Reason:&'static str,
}

/// Emits the typed decision rows and the matching exclusion patterns from one
/// table, so a pattern cannot outlive its decision or drift from its reason.
macro_rules! Declare {

	($( ($Directory:literal, $Decision:expr, $Capability:literal, $Reason:literal) ),* $(,)?) => {
		/// Every omitted upstream built-in directory with its typed decision.
		pub const Entries:&[Entry] = &[
			$( Entry { Directory:$Directory, Decision:$Decision, Capability:$Capability, Reason:$Reason } ),*
		];

		/// The `/extensions/<Directory>` path patterns for `Entries`.
		pub const Patterns:&[&str] = &[
			$( concat!("/extensions/", $Directory) ),*
		];
	};
}

Declare!(
	(
		"copilot",

		Decision::Proprietary,

		"chat",

		"upstream bundled dist/ build with its own esbuild pipeline; the product ships no model backend, no defaultChatAgent and no Copilot extension"
	),

	(
		"tunnel-forwarding",

		Decision::Blocked { Dependency:"code-tunnel/code-tunnel-insiders binary (upstream cli/, not built or staged) and a GitHub authentication session" },

		"remote",

		"remote tunnel port forwarding built-in; it spawns the upstream code-tunnel CLI with a GitHub session token, and the product ships neither that CLI binary nor a GitHub session owner"
	),

	(
		"vscode-api-tests",

		Decision::TestOnly,

		"test",

		"upstream API test extension; staged only by an opt-in TestStage build (Test/Build/Extension)"
	),

	(
		"vscode-colorize-perf-tests",

		Decision::TestOnly,

		"test",

		"upstream Electron colorization performance test extension; excluded from the product tree"
	),

	(
		"vscode-colorize-tests",

		Decision::TestOnly,

		"test",

		"upstream Electron colorization test extension; excluded from the product tree"
	),
);
