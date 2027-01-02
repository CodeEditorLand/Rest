//! # Test::Build::Extension::Catalog::Suites: the eight upstream test-web-integration extension-host suites
//!
//! ## Contract
//!
//! - `Const`: the eight suite rows.
//!
//! ## Limits
//!
//! - Literal table only; no runtime behavior.

/// The eight upstream `test-web-integration` extension-host suites.
pub const Const: &[Suite] = &[
	Suite {
		Compile: "vscode-api-tests",

		Development_Path: "extensions/vscode-api-tests",

		Extension: "vscode-api-tests",

		ID: "vscode-api-tests/singlefolder-tests",

		Test_Prefix: "singlefolder-tests",

		Tests_Path: "extensions/vscode-api-tests/out/singlefolder-tests",

		Workspace: Some("extensions/vscode-api-tests/testWorkspace"),
	},
	Suite {
		Compile: "vscode-api-tests",

		Development_Path: "extensions/vscode-api-tests",

		Extension: "vscode-api-tests",

		ID: "vscode-api-tests/workspace-tests",

		Test_Prefix: "workspace-tests",

		Tests_Path: "extensions/vscode-api-tests/out/workspace-tests",

		Workspace: Some(
			"extensions/vscode-api-tests/testworkspace.code-workspace",
		),
	},
	Suite {
		Compile: "typescript-language-features",

		Development_Path: "extensions/typescript-language-features",

		Extension: "typescript-language-features",

		ID: "typescript-language-features",

		Test_Prefix: "unit",

		Tests_Path: "extensions/typescript-language-features/out/test/unit",

		Workspace: Some(
			"extensions/typescript-language-features/test-workspace",
		),
	},
	Suite {
		Compile: "markdown-language-features",

		Development_Path: "extensions/markdown-language-features",

		Extension: "markdown-language-features",

		ID: "markdown-language-features",

		Test_Prefix: "",

		Tests_Path: "extensions/markdown-language-features/out/test",

		Workspace: Some("extensions/markdown-language-features/test-workspace"),
	},
	Suite {
		Compile: "emmet",

		Development_Path: "extensions/emmet",

		Extension: "emmet",

		ID: "emmet",

		Test_Prefix: "",

		Tests_Path: "extensions/emmet/out/test",

		Workspace: Some("extensions/emmet/test-workspace"),
	},
	Suite {
		Compile: "git",

		Development_Path: "extensions/git",

		Extension: "git",

		ID: "git",

		Test_Prefix: "",

		Tests_Path: "extensions/git/out/test",

		Workspace: None,
	},
	Suite {
		Compile: "ipynb",

		Development_Path: "extensions/ipynb",

		Extension: "ipynb",

		ID: "ipynb",

		Test_Prefix: "",

		Tests_Path: "extensions/ipynb/out/test",

		Workspace: None,
	},
	Suite {
		Compile: "configuration-editing",

		Development_Path: "extensions/configuration-editing",

		Extension: "configuration-editing",

		ID: "configuration-editing",

		Test_Prefix: "",

		Tests_Path: "extensions/configuration-editing/out/test",

		Workspace: None,
	},
];

use super::Suite::Struct as Suite;
