//! # Test::Build::Extension::Catalog::Compiles: the upstream extension test compile roots
//!
//! ## Contract
//!
//! - `Const`: the seven compile root rows.
//!
//! ## Limits
//!
//! - Literal table only; no runtime behavior.

/// The upstream extension test compile roots.
pub const Const: &[Compile] = &[
	Compile {
		Escape: &["../../*"],

		Extension: "vscode-api-tests",

		ID: "vscode-api-tests",

		Output: "extensions/vscode-api-tests/out",

		Source: "extensions/vscode-api-tests/src",

		Skip: &[],
	},
	Compile {
		Escape: &["../*"],

		Extension: "typescript-language-features",

		ID: "typescript-language-features",

		Output: "extensions/typescript-language-features/out/test",

		Source: "extensions/typescript-language-features/src/test",

		// The shared helpers (`testUtils.ts`, `suggestTestHelpers.ts`) and the
		// legacy runner `index.ts` live at `src/test`, one level above the unit
		// suite. Only the web integration suite's `unit/` folder is runnable;
		// the desktop `smoke/` tests are not part of the eight suites.
		Skip: &["smoke/"],
	},
	Compile {
		Escape: &["../*"],

		Extension: "markdown-language-features",

		ID: "markdown-language-features",

		Output: "extensions/markdown-language-features/out/test",

		Source: "extensions/markdown-language-features/src/test",

		Skip: &[],
	},
	Compile {
		Escape: &["../*"],

		Extension: "emmet",

		ID: "emmet",

		Output: "extensions/emmet/out/test",

		Source: "extensions/emmet/src/test",

		Skip: &[],
	},
	Compile {
		Escape: &["../*"],

		Extension: "git",

		ID: "git",

		Output: "extensions/git/out/test",

		Source: "extensions/git/src/test",

		Skip: &[],
	},
	Compile {
		Escape: &["../*"],

		Extension: "ipynb",

		ID: "ipynb",

		Output: "extensions/ipynb/out/test",

		Source: "extensions/ipynb/src/test",

		Skip: &[],
	},
	Compile {
		Escape: &["../*"],

		Extension: "configuration-editing",

		ID: "configuration-editing",

		Output: "extensions/configuration-editing/out/test",

		Source: "extensions/configuration-editing/src/test",

		Skip: &[],
	},
];

use super::Compile::Struct as Compile;
