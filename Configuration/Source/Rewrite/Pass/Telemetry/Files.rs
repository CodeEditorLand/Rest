//! # Rewrite::Pass::Telemetry::Files

/// Rewrite the 1DS endpoint literals under `Root` to an unreachable host.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root.join("vs/platform/telemetry/common/1dsAppender.js");

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		return Report::default();
	};

	if Text.contains(Marker) {
		return Report { Written:Vec::new(), Unchanged:1 };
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
		println!(
			"warn\ttelemetry: {} carries none of the declared 1DS endpoint \
			 literals; no endpoint was rewritten",
			Path.display()
		);

		return Report { Written:Vec::new(), Unchanged:1 };
	}

	Next = format!("{Marker}\n{Next}");

	if std::fs::write(&Path, Next).is_ok() {
		Report { Written:vec![Path], Unchanged:0 }
	} else {
		Report::default()
	}
}

use std::path::{Path, PathBuf};

use crate::Rewrite::Pass::Telemetry::{
	Hosts::Const as Hosts,
	Marker::Const as Marker,
	Report::Struct as Report,
};
