//! # Rewrite::Shapes::Product::Replacements

/// The replacement pairs, longest `From` first so a specific identity
/// (`.vscode-oss`) is not eaten by its generic suffix (`code-oss`).
pub(crate) const Const:&[(&str, &str)] = &[
	("com.visualstudio.code.oss", "fiddee.editor"),

	(".vscode-server-oss", ".fiddee-server"),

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
