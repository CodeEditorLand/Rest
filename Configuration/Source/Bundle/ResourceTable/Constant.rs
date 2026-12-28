//! # Bundle::ResourceTable::Constant: stable generated constant names
//!
//! ## Contract
//!
//! - `Module(<Host>) -> String`: the generated Rust module identifier of one
//!   host (`Tauri`, `Tauri_Embed`, `Tauri_Server`, `Node`, `Sky`, `Frontend` or
//!   `Bundle`); non-alphanumeric characters become `_` and each ASCII word
//!   keeps its first letter's case.
//! - `Alias(<Destination>) -> Option<&'static str>`: the stable constant name
//!   of a well-known resource destination. Every runtime consumer names the
//!   constant, never the path literal; an unknown destination falls back to
//!   `Name(<Host>, <Destination>)`.
//! - `Name(<Host>, <Destination>) -> String`: a deterministic identifier for
//!   any destination, used by the generated Rust table and include constants.
//! - `Quote(<Value>) -> String`: a Rust double-quoted string literal with
//!   backslash, quote, newline, carriage-return and tab escapes.
//!
//! ## Limits
//!
//! - This is the single authored naming policy for generated resource
//!   constants; it never reads a file and never changes a destination path.
//! - Two rows on different hosts may share a name because the generated
//!   constants live in per-host modules.

/// The generated Rust module identifier of one host.
pub fn Module(Host:&str) -> String {

	let mut Out = String::new();

	for Character in Host.chars() {
		if Character.is_ascii_alphanumeric() {
			Out.push(Character);
		} else {
			Out.push('_');
		}
	}

	if Out.is_empty() { String::from("Resource") } else { Out }
}

/// The stable constant name of a well-known destination, if any.
pub fn Alias(Destination:&str) -> Option<&'static str> {

	match Destination {
		"Cocoon/Target/Bootstrap/Implementation/Cocoon" => {
			Some("Cocoon_Bootstrap")
		},

		"extensions.manifest.json" => Some("Extensions_Manifest"),

		"product.json" => Some("Product_Manifest"),

		"package.json" => Some("Package_Manifest"),

		"MountainRoute/Proto/Vine.proto" => Some("Vine_Protocol"),

		"Favicon" => Some("Favicon"),

		"Isolation" => Some("Isolation"),

		"Manifest.json" => Some("Shell_Manifest"),

		"_astro" => Some("Astro"),

		"index.html" => Some("Index_Document"),

		"Static/Application" => Some("Static_Application"),

		"Static/Application/vs" => Some("Static_Application_VSCode"),

		"Static/Application/extensions" => {
			Some("Static_Application_Extensions")
		},

		"Static/Application/extensions.manifest.json" => {
			Some("Static_Application_Extensions_Manifest")
		},

		"Static/Application/node_modules" => {
			Some("Static_Application_Node_Modules")
		},

		"Static/Application/node_modules.asar" => {
			Some("Static_Application_Node_Modules_ASAR")
		},

		"Static/Application/product.json" => {
			Some("Static_Application_Product_Manifest")
		},

		"Static/extensions" => Some("Static_Extensions"),

		"Static/extensions.manifest.json" => Some("Static_Extensions_Manifest"),

		"Static/node_modules" => Some("Static_Node_Modules"),

		"Static/node_modules.asar" => Some("Static_Node_Modules_ASAR"),

		"Worker.js" => Some("Worker_Script"),

		"Worker" => Some("Worker_Directory"),

		"Telemetry" => Some("Telemetry"),

		"Server/Target/Microsoft/VSCode/serve.js" => Some("Serve_Script"),

		"Server/Target/Microsoft/VSCode/out" => Some("Out_Directory"),

		"Server/Target/Microsoft/VSCode/extensions" => {
			Some("Extensions_Directory")
		},

		"Server/Target/Microsoft/VSCode/extensions.manifest.json" => {
			Some("Extensions_Manifest")
		},

		"Server/Target/Microsoft/VSCode/node_modules" => Some("Node_Modules"),

		"Server/Target/Microsoft/VSCode/package.json" => {
			Some("Package_Manifest")
		},

		"Server/Target/Microsoft/VSCode/product.json" => {
			Some("Product_Manifest")
		},

		"Server/Target/Microsoft/VSCode/resources/server" => {
			Some("Resources_Server")
		},

		"out" => Some("Out_Directory"),

		"extensions" => Some("Extensions_Directory"),

		"serve.js" => Some("Serve_Script"),

		"resources/server" => Some("Resources_Server"),

		"node_modules.asar" => Some("Node_Modules_ASAR"),

		_ => None,
	}
}

/// A deterministic Rust identifier for any destination.
pub fn Name(Host:&str, Destination:&str) -> String {

	if let Some(Alias) = Alias(Destination) {
		return format!("{}_{Alias}", Module(Host));
	}

	let mut Out = Module(Host);

	for Segment in
		Destination.split(|Character:char| !Character.is_ascii_alphanumeric())

	{
		if Segment.is_empty() {
			continue;
		}

		Out.push('_');

		Out.push_str(&Token(Segment));
	}

	Out
}

/// One identifier token for a destination path segment.
fn Token(Segment:&str) -> String {

	match Segment.to_ascii_lowercase().as_str() {
		"js" | "mjs" | "cjs" => String::from("Script"),

		"json" => String::from("JSON"),

		"asar" => String::from("ASAR"),

		"vs" => String::from("VSCode"),

		"nls" => String::from("NLS"),

		"css" => String::from("CSS"),

		"ttf" => String::from("TTF"),

		"woff2" => String::from("WOFF2"),

		"html" => String::from("HTML"),

		"md" => String::from("Markdown"),

		"proto" => String::from("Protocol"),

		"wasm" => String::from("WASM"),

		"ico" => String::from("ICO"),

		"png" => String::from("PNG"),

		"svg" => String::from("SVG"),

		Other => {
			let mut Out = String::new();

			for Character in Other.chars() {
				if Character.is_ascii_alphanumeric() {
					if Out.is_empty() {
						Out.push(Character.to_ascii_uppercase());
					} else {
						Out.push(Character);
					}
				}
			}

			if Out.is_empty() { String::from("Resource") } else { Out }
		},
	}
}

/// A Rust double-quoted string literal for `Value`.
pub fn Quote(Value:&str) -> String {

	let mut Out = String::from("\"");

	for Character in Value.chars() {
		match Character {
			'\\' => Out.push_str("\\\\"),

			'"' => Out.push_str("\\\""),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			Other => Out.push(Other),
		}
	}

	Out.push('"');

	Out
}
