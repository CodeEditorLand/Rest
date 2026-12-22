//! # Rewrite::Telemetry: the 1DS telemetry endpoints point at an unreachable host
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the one owned module
//!   `vs/platform/telemetry/common/1dsAppender.js` under `Root` so the two
//!   1DS endpoint literals (`https://mobile.events.data.microsoft.com/...`) point
//!   at the unreachable `https://telemetry.invalid/...` host instead.
//! - `MUST` be marker-guarded (`/* LAND_TELEMETRY_ENDPOINT_BLOCKED */`) and
//!   idempotent: a module that already carries the marker, or carries neither
//!   endpoint, is reported `Unchanged`.
//! - Refuses a missing module or a skip by returning `Report::default()`
//!   (mechanism: `let Ok(Text) = ... else`).
//!
//! ## Limits
//!
//! - Rewrites the endpoint literals only; the appender code itself is
//!   unchanged (an event that is sent still fails its POST).
//! - The runtime `Wind/Shim/NetworkProxy` telemetry blocklist (stale hosts
//!   `dc.services.visualstudio.com`/`vortex.data.microsoft.com`, matching
//!   nothing in the compiled tree) is separate and may be dropped once this
//!   pass is in the tree.

use std::path::{Path, PathBuf};

/// What the telemetry pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
	/// The module whose bytes were changed.
	pub Written:Vec<PathBuf>,

	/// The module that already carried the marker (or had no endpoint).
	pub Unchanged:usize,
}

/// The marker the rewritten module carries.
const Marker:&str = "/* LAND_TELEMETRY_ENDPOINT_BLOCKED */";

/// The endpoint host literals the rewrite replaces.
const Hosts:&[(&str, &str)] = &[
	(
		"https://mobile.events.data.microsoft.com/OneCollector/1.0",
		"https://telemetry.invalid/OneCollector/1.0",
	),
	(
		"https://mobile.events.data.microsoft.com/ping",
		"https://telemetry.invalid/ping",
	),
];

/// Rewrite the 1DS endpoint literals under `Root` to an unreachable host.
pub fn Files(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root.join("vs/platform/telemetry/common/1dsAppender.js");

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		return Report::default();
	};

	if Text.contains(Marker) {
		return Report {
			Written:Vec::new(),

			Unchanged:1,
		};
	}

	let mut Next = Text.clone();

	let mut Touched = false;

	for (From, To) in Hosts {
		if Next.contains(From) {
			Next = Next.replacen(From, To, 1);

			Touched = true;
		}
	}

	if !Touched {
		return Report {
			Written:Vec::new(),

			Unchanged:1,
		};
	}

	Next = format!("{Marker}\n{Next}");

	if std::fs::write(&Path, Next).is_ok() {
		Report {
			Written:vec![Path],

			Unchanged:0,
		}
	} else {
		Report::default()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The pass rewrites once, then reports the module unchanged.
	#[test]
	fn telemetry_endpoints_rewritten_once() {
		let Dir = std::env::temp_dir().join(format!(
			"rest-telemetry-rewrite-{}",
			std::process::id()
		));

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

		assert!(Text.contains(Marker), "the rewritten module carries the marker");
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
}
