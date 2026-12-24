//! # Rewrite::Pass::Asset::Tests::network_asset_uri_rewritten_once


	/// The pass rewrites once, then reports the module unchanged.
	#[test]
	fn network_asset_uri_rewritten_once() {
		let Dir = std::env::temp_dir()
			.join(format!("rest-asset-rewrite-{}", std::process::id()));

		let Path = Dir.join("vs/base/common/network.js");

		let _ = std::fs::remove_dir_all(&Dir);

		std::fs::create_dir_all(Path.parent().expect("parent")).expect("mkdir");

		std::fs::write(
			&Path,
			format!(
				"{Original}platform.isNative) {{\n\t\t\treturn uri;\n\t\t}}\n",
				Original = Original,
			),
		)
		.expect("write");

		assert_eq!(
			Files(&Dir, false).Written.len(),
			1,
			"first pass writes the module"
		);

		let Text = std::fs::read_to_string(&Path).expect("read");

		assert!(Text.contains(Marker), "marker present");

		assert!(Text.contains(Mount), "the dev-server mount is named");

		assert!(
			Text.contains("Schemas.vscodeFileResource"),
			"custom-scheme assets are remapped as well as file URIs"
		);

		assert!(
			Text.contains("/^https?:$/"),
			"HTTP localhost origins are covered, not only HTTPS"
		);

		let Second = Files(&Dir, false);

		assert_eq!(Second.Written.len(), 0, "second pass is a no-op");

		assert_eq!(Second.Unchanged, 1);

		let _ = std::fs::remove_dir_all(&Dir);
	}

use std::path::Path;
use std::path::PathBuf;
use crate::Rewrite::Pass::Asset::Marker::Const as Marker;
use crate::Rewrite::Pass::Asset::Original::Const as Original;
use crate::Rewrite::Pass::Asset::Mount::Const as Mount;
use crate::Rewrite::Pass::Asset::Files::Fn as Files;
