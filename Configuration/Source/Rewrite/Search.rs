//! # Rewrite::Search: a Mountain-backed search provider in the desktop workbench
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the one owned module
//!   `vs/workbench/services/search/electron-browser/searchService.js` under
//!   `Root` so `ISearchService` is registered as a `SearchService` subclass
//!   that registers `file` and `text` providers on `Schemas.file` calling
//!   Mountain's `search:findFiles` / `search:findInFiles` through
//!   `MountainIPCInvoke` (this route has no extension host, so nothing else
//!   registers a provider and Search returns nothing).
//! - `MUST` be marker-guarded (`/*! LAND_SEARCH_PROVIDER */`, the legal comment
//!   the compiled `Search/Service.ts` carries; the bare marker text also
//!   recognises the plain-comment marker an earlier build wrote) and
//!   idempotent: a module that already carries the marker is rewritten only
//!   when it differs from the compiled replacement, and a module that does not
//!   carry the compiled `Search/Registration.ts` anchor is reported
//!   `Unchanged`.
//! - `MUST` map Mountain's `FileMatch` rows (`resource`, `matches[].preview`,
//!   `lineNumber`, 0-based `columns`) to VS Code's `FileMatch` /
//!   `TextSearchMatch` (`rangeLocations` with 1-based columns), returning `{
//!   limitHit, results, messages }` from `textSearch` and `{ limitHit, results
//!   }` from `fileSearch`. `textSearch` reads the pattern from
//!   `ITextQuery.contentPattern` (`.pattern` plus its flags) and passes the
//!   query's `folderQueries` as `options.folders` so Mountain searches the
//!   workspace the renderer opened (`?folder=`) even when its own workspace
//!   folders were not synced.
//! - Every provider call carries a `wind-<salt>-<n>` correlation id; a
//!   cancelled provider token sends a `MountainIPCReceiveMessage` `Cancel`
//!   envelope for that id so Mountain aborts the search task and flips the
//!   ripgrep cancellation flag (`IPC::Cancellation::BindCurrent`).
//! - Refuses a missing module or a skip by returning `Report::default()`.
//!
//! ## Limits
//!
//! - Cancellation is cooperative: an aborted query rejects and Mountain stops
//!   at its next boundary; results already delivered through the progress
//!   callback stay delivered.
//! - Only the `file` scheme is served; other schemes have no provider.

use std::path::{Path, PathBuf};

/// What the search-provider pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
	/// The module whose bytes were changed.
	pub Written:Vec<PathBuf>,

	/// The module that already carried the marker (or lacked the original).
	pub Unchanged:usize,
}

/// The marker the rewritten module carries (`/*! LAND_SEARCH_PROVIDER */`);
/// the bare text also recognises the plain-comment marker an earlier build
/// wrote, so a live tree is repaired, not skipped.
const Marker:&str = "LAND_SEARCH_PROVIDER";

/// The compiled `Search/Registration.ts` anchor: the upstream registration
/// text the rewrite replaces. Live when the watch compiled it.
fn Original() -> String {
	crate::Rewrite::Live_Compiled(
		"Search",
		"Registration",
		crate::Rewrite::Compiled!("Search", "Registration"),
	)
}

/// The compiled `Search/Service.ts` replacement module: a `SearchService`
/// subclass registering the Mountain-backed file and text providers. Live
/// when the watch compiled it.
fn Replacement() -> String {
	crate::Rewrite::Live_Compiled(
		"Search",
		"Service",
		crate::Rewrite::Compiled!("Search", "Service"),
	)
}

/// Rewrite the search service module under `Root` to register the Mountain
/// provider.
pub fn Files(Root:&Path, Skip:bool) -> Report {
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

#[cfg(test)]
mod tests {
	use super::*;

	/// The pass rewrites once, then reports the module unchanged.
	#[test]
	fn search_provider_rewritten_once() {
		let Dir = std::env::temp_dir()
			.join(format!("rest-search-rewrite-{}", std::process::id()));

		let Path = Dir.join(
			"vs/workbench/services/search/electron-browser/searchService.js",
		);

		std::fs::create_dir_all(Path.parent().expect("parent")).expect("mkdir");

		std::fs::write(&Path, Original()).expect("write");

		assert_eq!(
			Files(&Dir, false).Written.len(),
			1,
			"first pass writes the module"
		);

		let Text = std::fs::read_to_string(&Path).expect("read");

		assert!(Text.contains(Marker), "marker present");

		assert!(
			Text.contains("MountainSearchService")
				&& Text.contains("search:findInFiles")
				&& Text.contains("search:findFiles"),
			"provider registered"
		);

		let Second = Files(&Dir, false);

		assert_eq!(Second.Written.len(), 0, "second pass is a no-op");

		assert_eq!(Second.Unchanged, 1);

		let _ = std::fs::remove_dir_all(&Dir);
	}
}
