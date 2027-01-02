//! # Test::Extension::WebviewBundleResolvesRelativeStagingRoot: a relative staging root (the shape `Server::Run` passes: `Paths.Target` is the relative `Target/Microsoft/VSCode.staging` sibling) still

/// A relative staging root (the shape `Server::Run` passes: `Paths.Target` is
/// the relative `Target/Microsoft/VSCode.staging` sibling) still bundles the
/// declared notebook renderer from its `src/index.ts`; Rolldown must receive
/// absolute paths rather than a relative CWD joined with a relative entry.
#[tokio::test]
pub async fn Fn() {
	let Unique = format!(
		"land-webview-relative-{}-{}",
		std::process::id(),
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Each| Each.as_nanos())
			.unwrap_or(0)
	);

	// Relative to the crate root (the test process working directory), like
	// the staging root a `Rest Server` run uses.
	let Relative = std::path::PathBuf::from("Target")
		.join("tmp")
		.join(&Unique)
		.join("extensions");

	let Renderer = Relative.join("notebook-renderers");

	let Source = Renderer.join("src");

	std::fs::create_dir_all(&Source).expect("renderer src");

	std::fs::write(
		Renderer.join("package.json"),

		r#"{"name":"builtin-notebook-renderers","publisher":"vscode","version":"10.0.0"}"#,
	)
	.expect("renderer manifest");

	std::fs::write(
		Source.join("index.ts"),
		"export const activate = () => ({ renderOutputItem: () => {} });\n",
	)
	.expect("renderer source");

	let Written = LibraryRest::Extension::Webview::Fn(&Relative)
		.await
		.expect("relative staging root bundles the notebook renderer");

	assert!(
		Written >= 1,
		"the notebook renderer bundle must be written, got {Written}"
	);

	let Built = Renderer.join("renderer-out").join("index.js");

	assert!(Built.is_file(), "renderer bundle missing at {}", Built.display());

	let Text = std::fs::read_to_string(&Built).expect("read renderer bundle");

	assert!(
		Text.contains("renderOutputItem"),
		"the bundled renderer keeps its activate export: {Text}"
	);

	let _ = std::fs::remove_dir_all(Relative.parent().expect("fixture root"));
}
