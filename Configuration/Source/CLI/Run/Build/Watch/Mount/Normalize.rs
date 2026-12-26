//! # CLI::Run::Build::Watch::Mount::Normalize: normalize a request path
//!
//! ## Contract
//!
//! - `Fn(<Relative>) -> String`: strips `Static/Application/out/`, maps
//!   `Static/node_modules/` and `Static/node_modules.asar/` to
//!   `Static/Application/node_modules/`, and maps
//!   `Static/extensions.manifest.json` to the root manifest.
//!
//! ## Limits
//!
//! - Only the listed workbench spellings are rewritten.

/// Normalize a request path the way the workbench resolves its asset URLs:
/// strip `Static/Application/out/`, map `Static/node_modules/` and
/// `Static/node_modules.asar/` to `Static/Application/node_modules/` (VS Code's
/// `nodeModulesPath` is `vs/../../node_modules`, which the bundle serves from
/// the full `node_modules`), and map `Static/extensions.manifest.json` to the
/// root `extensions.manifest.json` (the builtin scanner fetches
/// `vs/../../extensions.manifest.json`).
pub(super) fn Fn(Relative:&str) -> String {

	let mut Text = match Relative.strip_prefix("Static/Application/out/") {
		Some(Rest) => format!("Static/Application/{Rest}"),

		None => Relative.to_string(),
	};

	for Prefix in ["Static/node_modules.asar/", "Static/node_modules/"] {
		if let Some(Rest) = Text.strip_prefix(Prefix) {
			Text = format!("Static/Application/node_modules/{Rest}");

			break;
		}
	}

	match Text.as_str() {
		"Static/extensions.manifest.json" => {
			String::from("extensions.manifest.json")
		},

		_ => Text,
	}
}
