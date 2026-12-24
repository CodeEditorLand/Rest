//! # Rewrite::Pass::Telemetry::Tests::telemetry_endpoints_rewritten_once

use std::path::Path;
use std::path::PathBuf;
use crate::Rewrite::Pass::Telemetry::Marker::Const as Marker;
use crate::Rewrite::Pass::Telemetry::Files::Fn as Files;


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
			 const endpointHealthUrl = \"https://mobile.events.data.microsoft.com/ping\";\n",
		)
		.unwrap();

		let First = Files(&Dir, false);

		assert_eq!(First.Written.len(), 1, "first run rewrites the module");

		assert_eq!(First.Unchanged, 0);

		let Text = std::fs::read_to_string(&Path).unwrap();

		assert!(
			Text.contains(Marker),
			"the rewritten module carries the marker"
		);

		assert!(
			Text.contains("https://telemetry.invalid/OneCollector/1.0"),
			"the endpoint is rewritten to the unreachable host"
		);

		assert!(
			!Text.contains("mobile.events.data.microsoft.com"),
			"no live telemetry endpoint remains"
		);

		let Second = Files(&Dir, false);

		assert_eq!(Second.Written.len(), 0, "second run is a no-op");

		assert_eq!(Second.Unchanged, 1);

		let _ = std::fs::remove_dir_all(&Dir);
	}
