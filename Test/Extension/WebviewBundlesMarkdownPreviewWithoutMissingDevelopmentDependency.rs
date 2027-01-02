//! # Test::Extension::WebviewBundlesMarkdownPreviewWithoutMissingDevelopmentDependency: the pinned `markdown-language-features/preview-src/index.ts` imports `lodash.throttle`, an upstream devDependency that upstream bundles into `media/index.js`

/// The pinned upstream `markdown-language-features/preview-src/index.ts`
/// imports `lodash.throttle`, an upstream devDependency that upstream's
/// `esbuild.webview.mts` bundles into `media/index.js`. Land's pnpm workspace
/// does not install that devDependency, so `Extension::Webview` must alias the
/// exact module specifier to its embedded throttle shim: a browser bundle with
/// `__require("lodash.throttle")` throws before the preview script runs.
///
/// The sources are copied from the pinned upstream extension into a temporary
/// staging root under `Target/tmp/` so package resolution walks up to Rest's
/// installed `node_modules`, exactly as a real staging root under `Target/`
/// does.
#[tokio::test]
async fn Markdown_Preview_Bundles_The_Throttle_Shim_Without_Bare_Requires() {
	let Paths = LibraryRest::Layout::Default::Fn::Fn();

	let Upstream = Path::new(Paths.Dependency)
		.join(Paths.Extension)
		.join("markdown-language-features");

	assert!(
		Upstream.join("preview-src/index.ts").is_file(),
		"the pinned upstream markdown-language-features preview source must \
		 exist at {}",
		Upstream.display()
	);

	let Root = Unique_Root("land-webview-markdown-preview");

	let Extension = Root.join("markdown-language-features");

	Copy_Directory(
		&Upstream.join("preview-src"),
		&Extension.join("preview-src"),
	);

	std::fs::copy(
		Upstream.join("package.json"),
		Extension.join("package.json"),
	)
	.expect("copy markdown-language-features package.json");

	assert!(
		LibraryRest::Extension::Webview::Fn(&Root).await.expect(
			"markdown-language-features preview builds from upstream sources",
		) >= 1,
		"the preview bundle must be written"
	);

	let Built = Extension.join("media/index.js");

	assert!(
		Built.is_file(),
		"markdown preview bundle missing at {}",
		Built.display()
	);

	let Text = std::fs::read_to_string(&Built).expect("read markdown preview");

	assert!(!Text.is_empty(), "markdown preview must not be empty");

	assert!(
		Text.contains("scrollDisabledCount"),
		"the real upstream preview source must be bundled into media/index.js"
	);

	assert!(
		!Text.contains("__require(\"lodash.throttle\")")
			&& !Text.contains("__require('lodash.throttle')"),
		"media/index.js must not leave an unresolved lodash.throttle require"
	);

	assert!(
		!Text.contains("__require("),
		"media/index.js must not contain any unresolved bare require helper"
	);

	assert!(
		Text.contains("function Throttle"),
		"media/index.js must embed the authored throttle shim"
	);

	assert!(
		Text.contains("Throttled"),
		"media/index.js must embed the throttle wrapper implementation"
	);

	let _ = std::fs::remove_dir_all(Root.parent().expect("fixture root"));
}

/// A fresh staging root relative to the crate root (the test process working
/// directory) under `Target/tmp/`, so package resolution from the copied
/// extension directories walks up to Rest's installed `node_modules`.
fn Unique_Root(Prefix: &str) -> std::path::PathBuf {
	let Unique = format!(
		"{Prefix}-{}-{}",
		std::process::id(),
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Each| Each.as_nanos())
			.unwrap_or(0)
	);

	std::path::PathBuf::from("Target")
		.join("tmp")
		.join(Unique)
		.join("extensions")
}

/// Recursively copy `Source` into `Destination` (files only; the upstream
/// preview trees hold no symlinks).
fn Copy_Directory(Source: &Path, Destination: &Path) {
	std::fs::create_dir_all(Destination).expect("create fixture directory");

	for Each in std::fs::read_dir(Source).expect("read fixture directory") {
		let Each = Each.expect("fixture entry");

		let Path = Each.path();

		let Target = Destination.join(Each.file_name());

		if Path.is_dir() {
			Copy_Directory(&Path, &Target);
		} else {
			std::fs::copy(&Path, &Target).expect("copy fixture file");
		}
	}
}

use std::path::Path;
