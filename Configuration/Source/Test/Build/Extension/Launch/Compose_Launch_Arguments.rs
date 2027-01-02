//! # Test::Build::Extension::Launch::Compose_Launch_Arguments: the exact Mountain Open arguments for one suite
//!
//! ## Contract
//!
//! - `Fn(&Suite) -> Vec<String>`: `Open`, `--extensionDevelopmentPath`, `--ExtensionTestsPath`, the optional `--Workspace`/`--Folder` and the `--EnableProposedAPI` grants, all relative to Target.
//!
//! ## Limits
//!
//! - Pure; a temporary workspace is left for the launcher to supply as `--Folder`.

/// The exact `Mountain Open` arguments for one suite. Every path is relative
/// to `<Target>` (the staging root that owns `extensions/`), and a
/// `temporary` workspace is left for the launcher to supply as `--Folder`.
pub fn Fn(Suite: &Suite) -> Vec<String> {
	let mut Arguments = vec![String::from("Open")];

	Arguments.push(String::from("--extensionDevelopmentPath"));

	Arguments.push(Suite.Development_Path.to_string());

	Arguments.push(String::from("--ExtensionTestsPath"));

	Arguments.push(Suite.Tests_Path.to_string());

	if let Some(Workspace) = Suite.Workspace {
		Arguments.push(String::from(match Resolve_Workspace_Kind(Suite) {
			"workspace" => "--Workspace",

			_ => "--Folder",
		}));

		Arguments.push(Workspace.to_string());
	}

	for Grant in Resolve_Proposed_API_Grants(Suite) {
		Arguments.push(String::from("--EnableProposedAPI"));

		Arguments.push((*Grant).to_string());
	}

	Arguments
}

use super::Resolve_Proposed_API_Grants::Fn as Resolve_Proposed_API_Grants;
use super::Resolve_Workspace_Kind::Fn as Resolve_Workspace_Kind;
use super::super::Catalog::Suite::Struct as Suite;
