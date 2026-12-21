//! # Rewrite::Product: replace VS Code's build-time product identity with Land's
//!
//! ## Contract
//!
//! - `Apply(Text: &str) -> Option<String>`: replaces each declared `From`
//!   string with its Land `To` string (mechanism: `str::replace`), returning
//!   `None` when nothing matched.
//! - `Replacements`: the identity table, in the retired transform's order:
//!   product names, data folders, bundle id, URL protocol, application ids and
//!   telemetry names.
//! - `MUST` be idempotent: a replaced string no longer contains its `From`
//!   form, so a second pass returns `None` (mechanism: `Text.contains`).
//!
//! ## Limits
//!
//! - Plain text replacement on the compiled output, exactly as the retired
//!   transform did: an obfuscated upstream string is missed and the upstream
//!   value survives.
//! - The values are the `Element/Sky/Public/product.json` defaults; a product
//!   that changes its `product.json` must change the table too.
//!
//! Because: VS Code's build scripts embed "Code - OSS" identity in compiled JS
//! and HTML; the workbench reads `product.json` at runtime, but strings baked
//! into modules are only fixed by rewriting the emitted text.

/// The replacement pairs, longest `From` first so a specific identity
/// (`.vscode-oss`) is not eaten by its generic suffix (`code-oss`).
const Replacements:&[(&str, &str)] = &[
	("com.visualstudio.code.oss", "fiddee.editor"),
	(".vscode-server-oss", ".fiddee-server"),
	(".vscode-oss-shared", ".fiddee-shared"),
	("code-server-oss", "fiddee-server"),
	("Microsoft Code OSS", "FIDDEE"),
	("Microsoft.CodeOSS", "FIDDEE.Editor"),
	("code-tunnel-oss", "fiddee-tunnel"),
	(".vscode-oss", ".fiddee"),
	("code-oss://", "fiddee://"),
	("vscode-oss", "fiddee"),
	("Code - OSS", "FIDDEE"),
	("code-oss", "fiddee"),
	("CodeOSS", "FIDDEE"),
	("vscodeoss", "fiddee"),
];

/// Replace VS Code's product identity strings with Land's, or `None` when
/// nothing matched.
pub fn Apply(Text:&str) -> Option<String> {
	let mut Current = Text.to_string();

	let mut Changed = false;

	for (From, To) in Replacements {
		if Current.contains(From) {
			Current = Current.replace(From, To);

			Changed = true;
		}
	}

	match Changed {
		true => Some(Current),

		false => None,
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	/// Identity strings are replaced once and a second pass is `None`.
	#[test]
	fn Identity_Strings_Are_Replaced_Once() {
		let Text = "const a = \"Code - OSS\"; const b = \"code-oss\"; const c = \".vscode-oss\";";

		let Out = Apply(Text).expect("changed");

		assert!(Out.contains("FIDDEE"));

		assert!(Out.contains("fiddee"));

		assert!(Out.contains(".fiddee"));

		assert!(!Out.contains("Code - OSS"));

		assert_eq!(Apply(&Out), None);
	}

	/// A text with no identity string is unchanged.
	#[test]
	fn Plain_Text_Is_Unchanged() {
		assert_eq!(Apply("export const x = 1;"), None);
	}
}
