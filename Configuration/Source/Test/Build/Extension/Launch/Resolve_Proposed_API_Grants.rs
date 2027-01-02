//! # Test::Build::Extension::Launch::Resolve_Proposed_API_Grants: the proposed-API extension identifiers granted to a suite
//!
//! ## Contract
//!
//! - `Fn(&Suite) -> &'static [&'static str]`: only `vscode-api-tests` gets `vscode.vscode-api-tests`.
//!
//! ## Limits
//!
//! - Pure; no mutation.

/// The proposed-API extension identifiers the upstream script grants to a
/// suite: only the two `vscode-api-tests` invocations pass
/// `--enable-proposed-api=vscode.vscode-api-tests`.
pub fn Fn(Suite: &Suite) -> &'static [&'static str] {
	if Suite.Extension == "vscode-api-tests" {
		&["vscode.vscode-api-tests"]
	} else {
		&[]
	}
}

use super::super::Catalog::Suite::Struct as Suite;
