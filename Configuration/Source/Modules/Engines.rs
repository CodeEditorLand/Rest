//! # Modules::Engines: check a package's declared engine constraints
//!
//! ## Contract
//!
//! - `Declares(<Manifest>) -> bool`: whether the package manifest declares a
//!   string `engines.node` or `engines.npm` constraint.
//! - `Declares_Node`/`Declares_Npm`: whether the respective constraint is
//!   declared, so the caller only probes the host tool it needs.
//! - `Check(<Manifest>, <Node>, <Npm>) -> Vec<String>`: one warning per
//!   declared engine whose range the host version does not satisfy; an unknown
//!   host version or an uninterpretable range yields no warning.
//! - `Host_Node() -> Option<String>` and `Host_Npm() -> Option<String>`: the
//!   host tool version from the shared `Hosted::Environment::Toolchain`
//!   resolver, which honours `LAND_NODE_VERSION`/`LAND_NPM_VERSION` and then
//!   probes `node --version`/`npm --version`; `None` when the tool cannot be
//!   run or prints nothing.
//! - `MUST` warn rather than refuse: npm treats an engine mismatch as
//!   `EBADENGINE`, not a failed install, so placement still copies the package
//!   (mechanism: warnings returned to `Modules::Place::Fn`).
//!
//! ## Limits
//!
//! - A prerelease suffix is ignored by `Semver`; `pnpm`-style `engines.pnpm` is
//!   not checked because pnpm is the package manager, not the runtime host.
//! - The host versions are read once per placement and cached by the caller;
//!   the check never invokes a package manager to install anything.

/// Whether the manifest declares an `engines.node` or `engines.npm` string.
pub(in crate::Modules) fn Declares(Manifest: &serde_json::Value) -> bool {
	Declares_Field(Manifest, "node") || Declares_Field(Manifest, "npm")
}

/// Whether the manifest declares an `engines.node` string.
pub(in crate::Modules) fn Declares_Node(Manifest: &serde_json::Value) -> bool {
	Declares_Field(Manifest, "node")
}

/// Whether the manifest declares an `engines.npm` string.
pub(in crate::Modules) fn Declares_Npm(Manifest: &serde_json::Value) -> bool {
	Declares_Field(Manifest, "npm")
}

/// Whether one `engines.<Field>` constraint is a string.
fn Declares_Field(Manifest: &serde_json::Value, Field: &str) -> bool {
	let Some(Engines) = R!(Manifest |> Key("engines") |> Objected) else {
		return false;
	};

	R!(Engines |> Key(Field) |> Texted).is_some()
}

/// Warnings for declared engines the host versions do not satisfy.
pub(in crate::Modules) fn Check(
	Manifest: &serde_json::Value,

	Node: Option<&str>,

	Npm: Option<&str>,
) -> Vec<String> {
	let Some(Engines) = R!(Manifest |> Key("engines") |> Objected) else {
		return Vec::new();
	};

	let mut Warnings = Vec::new();

	for (Field, Host) in [("node", Node), ("npm", Npm)] {
		let Some(Range) = R!(Engines |> Key(Field) |> Texted) else {
			continue;
		};

		let Some(Host) = Host else {
			continue;
		};

		if Hosted::ExtensionCompatibility::Range::Satisfies::Fn(Range, Host)
			== Some(false)
		{
			Warnings.push(format!(
				"declares engines.{Field} `{Range}` but the host {Field} is \
				 {Host}"
			));
		}
	}

	Warnings
}

/// The host Node version, when it can be determined.
pub(in crate::Modules) fn Host_Node() -> Option<String> {
	Hosted::Environment::Toolchain::Resolve::Version_Text(
		Hosted::Environment::Toolchain::Tool::Tool::Node,
	)
}

/// The host npm version, when it can be determined.
pub(in crate::Modules) fn Host_Npm() -> Option<String> {
	Hosted::Environment::Toolchain::Resolve::Version_Text(
		Hosted::Environment::Toolchain::Tool::Tool::Npm,
	)
}

#[cfg(test)]
mod Tests;
