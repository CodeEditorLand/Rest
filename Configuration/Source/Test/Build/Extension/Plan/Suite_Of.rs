//! # Test::Build::Extension::Plan::Suite_Of: the suite a source belongs to, when it belongs to one
//!
//! ## Contract
//!
//! - `Fn(Compile_ID, Relative) -> Option<&'static str>`: the first suite of the compile root whose `Test_Prefix` owns the relative path; shared helpers above a suite folder stay suite-less.
//!
//! ## Limits
//!
//! - Pure; first match in catalog order.

/// The suite a source belongs to, when it belongs to one.
///
/// A suite owns the tests and helpers below its `Test_Prefix` (the whole
/// compile root when empty). Shared helpers above a suite folder, such as
/// `vscode-api-tests`'s `extension.ts`/`memfs.ts`/`utils.ts` and
/// `typescript-language-features`'s `testUtils.ts`/`suggestTestHelpers.ts`/
/// `index.ts`, stay suite-less.
pub(super) fn Fn(Compile_ID: &str, Relative: &str) -> Option<&'static str> {
	for Each in Suites {
		if Each.Compile != Compile_ID {
			continue;
		}

		if Each.Test_Prefix.is_empty()
			|| Relative.starts_with(&format!("{}/", Each.Test_Prefix))
		{
			return Some(Each.ID);
		}
	}

	None
}

use super::super::Catalog::Suites::Const as Suites;
