//! # Rewrite::Pass::Telemetry::Tests::telemetry_endpoints_rewritten_once: the pass rewrites once, then reports the module unchanged

/// The pass rewrites once, then reports the module unchanged.
#[test]
fn telemetry_endpoints_rewritten_once() {
	let Dir = std::env::temp_dir()
		.join(format!("rest-telemetry-rewrite-{}", std::process::id()));

	let Path = Dir.join("vs/platform/telemetry/common/1dsAppender.js");

	let _ = std::fs::remove_dir_all(&Dir);

	std::fs::create_dir_all(Path.parent().unwrap()).unwrap();

	std::fs::write(
			&Path,

			"const endpointUrl = \"https://mobile.events.data.microsoft.com/OneCollector/1.0\";\n\
			 const endpointHealthUrl = \"https://mobile.events.data.microsoft.com/ping\";\n\
			 const core = importAMDNodeModule(\"@microsoft/1ds-core-js\", \"bundle/ms.core.min.js\");\n\
			 const post = importAMDNodeModule(\"@microsoft/1ds-post-js\", \"bundle/ms.post.min.js\");\n",
		)
		.unwrap();

	let First = Files(&Dir, false);

	assert_eq!(First.Written.len(), 1, "first run rewrites the module");

	assert_eq!(First.Unchanged, 0);

	let Text = std::fs::read_to_string(&Path).unwrap();

	assert!(Text.contains(Marker), "the rewritten module carries the marker");

	assert!(
		Text.contains("https://telemetry.invalid/OneCollector/1.0"),
		"the endpoint is rewritten to the unreachable host"
	);

	assert!(
		!Text.contains("mobile.events.data.microsoft.com"),
		"no live telemetry endpoint remains"
	);

	assert!(
		Text.contains("bundle/es5/ms.core.min.js")
			&& Text.contains("bundle/es5/ms.post.min.js"),
		"the web appender requests the installed 4.x bundle subpaths"
	);

	assert!(
		!Text.contains("\"bundle/ms.core.min.js\"")
			&& !Text.contains("\"bundle/ms.post.min.js\""),
		"no legacy 1DS bundle subpath remains"
	);

	assert_eq!(Text.matches(Marker).count(), 1, "the marker is prepended once");

	let Second = Files(&Dir, false);

	assert_eq!(Second.Written.len(), 0, "second run is a no-op");

	assert_eq!(Second.Unchanged, 1);

	let _ = std::fs::remove_dir_all(&Dir);
}

use std::path::{Path, PathBuf};

use crate::Rewrite::Pass::Telemetry::{
	Files::Fn as Files,
	Marker::Const as Marker,
};
