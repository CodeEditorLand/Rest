//! # Rewrite::Shapes::Product::Replacements: the replacement pairs, longest `From` first so a specific identity (`.vscode-oss`) is not eaten by its generic suffix (`code-oss`)

/// The replacement pairs, longest `From` first so a specific identity
/// (`.vscode-oss`) is not eaten by its generic suffix (`code-oss`).
///
/// The right-hand side values are read from the generated
/// `Common::Generated::ProductIdentity` projection (projected from
/// `Element/Sky/Public/product.json` by `Maintain Codegen Identity`), never
/// hand-written here; the left-hand sides are upstream VS Code OSS identity
/// literals.
pub(crate) fn Pairs() -> Vec<(&'static str, String)> {
	use Common::Generated::ProductIdentity::{
		ProductApplicationName,
		ProductDarwinBundleIdentifier,
		ProductDataFolderName,
		ProductNameLong,
		ProductServerApplicationName,
		ProductServerDataFolderName,
		ProductURLProtocol,
	};

	vec![
		(
			"com.visualstudio.code.oss",
			ProductDarwinBundleIdentifier.to_string(),
		),
		(".vscode-server-oss", ProductServerDataFolderName.to_string()),
		(".vscode-oss-shared", ProductDataFolderName.to_string()),
		("code-server-oss", ProductServerApplicationName.to_string()),
		("Microsoft Code OSS", ProductNameLong.to_string()),
		("Microsoft.CodeOSS", format!("{ProductNameLong}.Editor")),
		("code-tunnel-oss", format!("{ProductURLProtocol}-tunnel")),
		(".vscode-oss", ProductDataFolderName.to_string()),
		("code-oss://", format!("{ProductURLProtocol}://")),
		("vscode-oss", ProductApplicationName.to_string()),
		("Code - OSS", ProductNameLong.to_string()),
		("code-oss", ProductApplicationName.to_string()),
		("CodeOSS", ProductNameLong.to_string()),
		("vscodeoss", ProductApplicationName.to_string()),
	]
}
