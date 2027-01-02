//! # Test::Build::Extension::Catalog::Carries: the verbatim vscode-api-tests extension tree pieces the suites need
//!
//! ## Contract
//!
//! - `Const`: the four carry rows.
//!
//! ## Limits
//!
//! - Literal table only; no runtime behavior.

/// The verbatim `vscode-api-tests` extension tree pieces the suites need.
pub const Const: &[Carry] = &[
	Carry {
		Directory: false,

		Source: "extensions/vscode-api-tests/package.json",
	},
	Carry {
		Directory: false,

		Source: "extensions/vscode-api-tests/testworkspace.code-workspace",
	},
	Carry {
		Directory: true,

		Source: "extensions/vscode-api-tests/testWorkspace",
	},
	Carry {
		Directory: true,

		Source: "extensions/vscode-api-tests/testWorkspace2",
	},
];

use super::Carry::Struct as Carry;
