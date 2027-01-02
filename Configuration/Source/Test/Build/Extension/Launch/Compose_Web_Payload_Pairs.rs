//! # Test::Build::Extension::Launch::Compose_Web_Payload_Pairs: the upstream test/integration/browser payload pairs for one suite
//!
//! ## Contract
//!
//! - `Fn(&Suite) -> Vec<Vec<String>>`: `extensionDevelopmentPath`, `extensionTestsPath`, `enableProposedApi` and `skipWelcome` in upstream order.
//!
//! ## Limits
//!
//! - Pure; paths stay relative to Target for the launcher to resolve.

/// The upstream `test/integration/browser` `payload` pairs for one suite, in
/// upstream order (paths relative to `<Target>`; the served-workbench launcher
/// resolves them to resource URIs on the server authority).
pub fn Fn(Suite: &Suite) -> Vec<Vec<String>> {
	vec![
		vec![
			String::from("extensionDevelopmentPath"),
			Suite.Development_Path.to_string(),
		],
		vec![String::from("extensionTestsPath"), Suite.Tests_Path.to_string()],
		vec![String::from("enableProposedApi"), String::new()],
		vec![String::from("skipWelcome"), String::from("true")],
	]
}

use super::super::Catalog::Suite::Struct as Suite;
