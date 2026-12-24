//! # Rewrite::Pass::Search::Files

use std::path::Path;
use std::path::PathBuf;
use crate::Rewrite::Pass::Search::Report::Struct as Report;
use crate::Rewrite::Pass::Search::Marker::Const as Marker;
use crate::Rewrite::Pass::Search::Original::Fn as Original;
use crate::Rewrite::Pass::Search::Replacement::Fn as Replacement;


/// Rewrite the search service module under `Root` to register the Mountain
/// provider.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root
		.join("vs/workbench/services/search/electron-browser/searchService.js");

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		return Report::default();
	};

	if Text.contains(Marker) {
		// The whole module is our replacement; rewrite it when the replacement
		// changed (the live watch updates the tree without a rebuild).
		let Service = Replacement();

		match Text.trim_end() == Service.trim_end() {
			true => {
				return Report { Written:Vec::new(), Unchanged:1 };
			},

			false => {
				if std::fs::write(&Path, Service).is_ok() {
					return Report { Written:vec![Path], Unchanged:0 };
				}

				return Report::default();
			},
		}
	}

	let Anchor = Original();

	let Service = Replacement();

	if !Text.contains(Anchor.trim_end()) {
		return Report { Written:Vec::new(), Unchanged:1 };
	}

	if std::fs::write(&Path, Text.replacen(Anchor.trim_end(), &Service, 1))
		.is_ok()
	{
		Report { Written:vec![Path], Unchanged:0 }
	} else {
		Report::default()
	}
}
