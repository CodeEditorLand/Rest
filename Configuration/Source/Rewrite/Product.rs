//! # Rewrite::Product: replace VS Code's build-time product identity with Land's
//!
//! ## Contract
//!
//! - `Apply(Text: &str) -> Option<String>`: replaces each declared `From`
//!   string with its Land `To` string (mechanism: `str::replace`), returning
//!   `None` when nothing matched.
//! - `Replacements`: the identity table, longest `From` first so a specific
//!   identity (`.vscode-oss-shared`) is not eaten by its generic suffix
//!   (`code-oss`): product names, data folders, bundle id, URL protocol,
//!   application ids and telemetry names.
//! - `MUST` be idempotent: a replaced string no longer contains its `From`
//!   form, so a second pass returns `None` (mechanism: `Text.contains`).
//! - `MUST` map the upstream OSS identity to the values
//!   `Element/Sky/Public/product.json` declares; `Table_Matches_Product_Json`
//!   fails when either side changes alone.
//!
//! ## Limits
//!
//! - Plain text replacement on the compiled output, exactly as the retired
//!   transform did: an obfuscated upstream string is missed and the upstream
//!   value survives.
//! - The win32/telemetry rows (`Microsoft Code OSS`, `CodeOSS`, `vscodeoss`,
//!   `code-tunnel-oss`) have no `product.json` field to compare against; they
//!   keep the retired transform's values.
//!
//! Because: VS Code's build scripts embed "Code - OSS" identity in compiled JS
//! and HTML; the workbench reads `product.json` at runtime, but strings baked
//! into modules are only fixed by rewriting the emitted text.

/// The replacement pairs, longest `From` first so a specific identity
/// (`.vscode-oss`) is not eaten by its generic suffix (`code-oss`).
const Replacements:&[(&str, &str)] = &[
	("com.visualstudio.code.oss", "fcd.editor"),
	(".vscode-server-oss", ".fcd-server"),
	(".vscode-oss-shared", ".fiddee"),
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

	/// Every product.json identity the table carries maps to the value
	/// `Element/Sky/Public/product.json` declares today.
	#[test]
	fn Table_Matches_Product_Json() {
		let Path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("../../Sky/Public/product.json");

		let Text =
			std::fs::read_to_string(&Path).expect("product.json is readable");

		let Json:serde_json::Value =
			serde_json::from_str(&Text).expect("product.json parses");

		let Field = |Name:&str| -> String {
			Json.get(Name)
				.and_then(|Each| Each.as_str())
				.unwrap_or_else(|| panic!("product.json has {Name}"))
				.to_string()
		};

		let Expect = [
			("Code - OSS", Field("nameLong")),
			("code-oss", Field("applicationName")),
			(".vscode-oss", Field("dataFolderName")),
			(".vscode-oss-shared", Field("sharedDataFolderName")),
			("code-server-oss", Field("serverApplicationName")),
			(".vscode-server-oss", Field("serverDataFolderName")),
			("com.visualstudio.code.oss", Field("darwinBundleIdentifier")),
			("code-oss://", format!("{}://", Field("urlProtocol"))),
		];

		for (From, To) in Expect {
			let Found = Replacements.iter().find(|(Each, _)| *Each == From);

			assert_eq!(
				Found.map(|(_, Each)| *Each),
				Some(To.as_str()),
				"the table maps `{From}` to product.json's value"
			);
		}
	}
}
