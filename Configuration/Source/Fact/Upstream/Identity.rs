//! # Fact::Upstream::Identity: the one version-agnostic upstream VS Code identity
//!
//! ## Contract
//!
//! - `Default_Root`: the pinned upstream VS Code source root relative to the
//!   Land root.
//! - `Configured_Root()`: the active upstream root: `LAND_VSCODE_SOURCE`
//!   (registered in `Hosted::Environment::Registry`) when set and non-empty,
//!   otherwise `Default_Root`; forward-slashed, trailing slash stripped.
//! - `Resolve(Land_Root) -> Upstream`: the typed upstream identity: `Root`,
//!   `Version` (from `<root>/package.json` `version`), `Commit` (git HEAD when
//!   the root is a checkout) and `Digest` (SHA-256 tree digest of `<root>/src`
//!   through `Hosted::Digest::Tree::Directory`).
//! - `Version_Of(<package.json text>) -> String`: parse the `version` field
//!   from upstream package.json text; empty when absent or invalid.
//! - `Resolve_Path(Land_Root) -> PathBuf`: the absolute or Land-root-relative
//!   path of `Configured_Root()`.
//! - `Input_Relative(<Relative>, <Root>)`: remap one declared input path that
//!   sits under `Default_Root` onto the active upstream root.
//! - `MUST` derive version, commit and digest from the selected upstream source
//!   itself; no version table or hard-coded current-version assumption.
//! - `MUST NOT` write files.
//!
//! ## Limits
//!
//! - A non-git source tree records an empty `Commit`; the `Digest` and per-row
//!   `SourceSHA256` remain authoritative.
//! - `Digest` covers `<root>/src` only; side-pass inputs outside `src` are
//!   recorded individually by `Fact::Manifest`.
//!
//! Because: old VS Code versions are supported by pointing
//! `LAND_VSCODE_SOURCE` at any checkout; facts, snapshots, the fact stage
//! cache and compatibility overlays carry that identity instead of assuming the
//! pinned tree.

/// Pinned upstream VS Code source root relative to the Land root.
pub const Default_Root: &str = "Dependency/Microsoft/Dependency/Editor";

/// Registered environment key selecting an alternate upstream VS Code checkout.
pub const Source_Key: &str = "LAND_VSCODE_SOURCE";

/// One resolved upstream VS Code identity.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Upstream {
	/// Active upstream root (root-relative or absolute).
	pub Root: String,

	/// Upstream product version from `<root>/package.json`.
	pub Version: String,

	/// Upstream git HEAD when the root is a checkout.
	pub Commit: String,

	/// SHA-256 tree digest of `<root>/src`.
	pub Digest: String,
}

/// Normalize a configured root: trim, forward slashes, strip trailing slash.
pub fn Normalize_Root(Value: &str) -> String {
	let Trimmed = Value.trim().replace('\\', "/");

	let mut Out = Trimmed.as_str();

	while let Some(Rest) = Out.strip_suffix('/') {
		Out = Rest;
	}

	Out.to_string()
}

/// The active upstream root: the registered override when set, else
/// `Default_Root`.
pub fn Configured_Root() -> String {
	let Override =
		Hosted::Environment::Read::String(Source_Key).unwrap_or_default();

	let Normalized = Normalize_Root(&Override);

	if Normalized.is_empty() { String::from(Default_Root) } else { Normalized }
}

/// Resolve the configured root against the Land root.
pub fn Resolve_Path(Land_Root: &Path) -> PathBuf {
	let Root = Configured_Root();

	let Candidate = PathBuf::from(&Root);

	if Candidate.is_absolute() { Candidate } else { Land_Root.join(Candidate) }
}

/// Parse the `version` field from upstream `package.json` text.
pub fn Version_Of(Package_JSON: &str) -> String {
	serde_json::from_str::<serde_json::Value>(Package_JSON)
		.ok()
		.and_then(|Value| {
			Value
				.get("version")
				.and_then(|Each| Each.as_str())
				.map(str::to_string)
		})
		.unwrap_or_default()
}

/// The current upstream commit, or an empty string when git cannot answer.
pub fn Commit_Of(Upstream: &Path) -> String {
	let Upstream_Text = Upstream.to_string_lossy().into_owned();

	let Specification = Hosted::Process::Specification::Specification::New("git")
		.With_Arguments(["-C", Upstream_Text.as_str(), "rev-parse", "HEAD"]);

	let Cancel = Hosted::Process::Cancellation::New();

	match Hosted::Process::Run::Block(&Specification, &Cancel) {
		Ok(Outcome) if Outcome.Success => {
			Outcome.Stdout.Text().trim().to_string()
		},

		_ => String::new(),
	}
}

/// Remap one declared input path under `Default_Root` onto the active root.
pub fn Input_Relative(Relative: &str, Root: &str) -> String {
	let Prefix = format!("{Default_Root}/");

	match Relative.strip_prefix(&Prefix) {
		Some(Rest) => format!("{Root}/{Rest}"),

		None => Relative.to_string(),
	}
}

/// Resolve the full upstream identity for `Land_Root`.
pub fn Resolve(Land_Root: &Path) -> Upstream {
	let Root = Configured_Root();

	let Path = Resolve_Path(Land_Root);

	let Version = Hosted::File::Reads::Read::Fn(&Path.join("package.json"))
		.map(|Text| Version_Of(&Text))
		.unwrap_or_default();

	let Commit = Commit_Of(&Path);

	let Digest = match Hosted::Digest::Tree::Directory(&Path.join("src")) {
		Ok((Digest, _Bytes)) => Digest,

		Err(_) => String::new(),
	};

	Upstream { Root, Version, Commit, Digest }
}

#[cfg(test)]
mod Test {
	#[test]
	fn version_reads_package_json_field() {
		assert_eq!(
			Version_Of("{\"name\":\"code-oss-dev\",\"version\":\"1.152.0\"}"),
			"1.152.0"
		);

		assert_eq!(Version_Of("{}"), "");

		assert_eq!(Version_Of("not json"), "");
	}

	#[test]
	fn root_normalization_and_input_remap_are_version_agnostic() {
		assert_eq!(
			Normalize_Root("  Dependency\\\\Editor/  "),
			"Dependency/Editor"
		);

		assert_eq!(Normalize_Root(""), "");

		assert_eq!(
			Input_Relative(
				"Dependency/Microsoft/Dependency/Editor/src/vscode-dts/vscode.d.ts",
				"../VSCode-1.80"
			),
			"../VSCode-1.80/src/vscode-dts/vscode.d.ts"
		);

		assert_eq!(
			Input_Relative("Require/Binaries.json", "../VSCode-1.80"),
			"Require/Binaries.json"
		);
	}

	use super::{Input_Relative, Normalize_Root, Version_Of};
}

use std::path::{Path, PathBuf};
