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
//! - `MUST` be marker-guarded (`/* LAND_SEARCH_PROVIDER */`) and idempotent:
//!   a module that already carries the marker, or does not carry the exact
//!   original registration text, is reported `Unchanged`.
//! - `MUST` map Mountain's `FileMatch` rows (`resource`, `matches[].preview`,
//!   `lineNumber`, 0-based `columns`) to VS Code's `FileMatch` /
//!   `TextSearchMatch` (`rangeLocations` with 1-based columns), returning
//!   `{ limitHit, results, messages }` from `textSearch` and
//!   `{ limitHit, results }` from `fileSearch`. `textSearch` reads the pattern
//!   from `ITextQuery.contentPattern` (`.pattern` plus its flags) and passes
//!   the query's `folderQueries` as `options.folders` so Mountain searches the
//!   workspace the renderer opened (`?folder=`) even when its own workspace
//!   folders were not synced.
//! - Refuses a missing module or a skip by returning `Report::default()`.
//!
//! ## Limits
//!
//! - Cancellation is not forwarded (`search:cancel` needs Mountain's internal
//!   search id); an aborted query still resolves.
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

/// The marker the rewritten module carries.
const Marker:&str = "/* LAND_SEARCH_PROVIDER */";

/// The original registration text the rewrite replaces.
const Original:&str = r#"import { InstantiationType, registerSingleton } from "../../../../platform/instantiation/common/extensions.js";
import { ISearchService } from "../common/search.js";
import { SearchService } from "../common/searchService.js";
registerSingleton(ISearchService, SearchService, InstantiationType.Delayed);"#;

/// The replacement module text: a `SearchService` subclass registering the
/// Mountain-backed file and text providers.
const Replacement:&str = r#"/* LAND_SEARCH_PROVIDER */
import { InstantiationType, registerSingleton } from "../../../../platform/instantiation/common/extensions.js";
import { IModelService } from "../../../../editor/common/services/model.js";
import { IEditorService } from "../../editor/common/editorService.js";
import { ITelemetryService } from "../../../../platform/telemetry/common/telemetry.js";
import { ILogService } from "../../../../platform/log/common/log.js";
import { IExtensionService } from "../../extensions/common/extensions.js";
import { IFileService } from "../../../../platform/files/common/files.js";
import { IUriIdentityService } from "../../../../platform/uriIdentity/common/uriIdentity.js";
import { FileMatch, ISearchService, SearchProviderType, TextSearchMatch } from "../common/search.js";
import { SearchService } from "../common/searchService.js";
import { Schemas } from "../../../../base/common/network.js";
import { URI } from "../../../../base/common/uri.js";
function _decorateParam(paramIndex, decorator) {
  return function(target, key) {
    decorator(target, key, paramIndex);
  };
}
function _decorate(decorators, target, key, desc) {
  const Count = arguments.length;
  let Result = Count < 3 ? target : desc === null ? desc = Object.getOwnPropertyDescriptor(
    target,
    key
  ) : desc;
  if (typeof Reflect === "object" && typeof Reflect.decorate === "function") {
    Result = Reflect.decorate(
      decorators,
      target,
      key,
      desc
    );
  } else {
    let Applied;
    for (let Index = decorators.length - 1; Index >= 0; Index--) {
      const Each = decorators[Index];
      if (Each) {
        Applied = (Count < 3 ? Each(Result) : Count > 3 ? Each(target, key, Result) : Each(
          target,
          key
        )) || Result;
      }
    }
    Result = Applied;
  }
  if (Count > 3 && Result) {
    Object.defineProperty(
      target,
      key,
      Result
    );
  }
  return Result;
}
const LandInvoke = (Method, Params) => {
  const Invoke = window.__TAURI__?.core?.invoke ?? window.__TAURI__?.invoke;
  if (typeof Invoke !== "function") {
    return Promise.reject(new Error("Mountain IPC unavailable"));
  }
  return Invoke("MountainIPCInvoke", { method: Method, params: Params });
};
const LandTextQuery = (Query) => {
  const Pattern = typeof Query.contentPattern === "string" ? { pattern: Query.contentPattern } : (Query.contentPattern || {});
  return {
    pattern: Pattern.pattern ?? Query.content ?? Query.pattern ?? "",
    isCaseSensitive: !!(Pattern.isCaseSensitive ?? Query.isCaseSensitive),
    isRegExp: !!(Pattern.isRegExp ?? Query.isRegExp),
    isWordMatch: !!(Pattern.isWordMatch ?? Query.isWordMatch),
    isMultiline: !!(Pattern.isMultiline ?? Query.isMultiline)
  };
};
const LandTextOptions = (Query) => {
  const Options = {};
  if (Query.includePattern) {
    Options.include = [Query.includePattern];
  }
  if (Query.excludePattern) {
    Options.exclude = Object.keys(Query.excludePattern);
  }
  if (typeof Query.maxResults === "number") {
    Options.maxResults = Query.maxResults;
  }
  if (Array.isArray(Query.folderQueries) && Query.folderQueries.length) {
    Options.folders = Query.folderQueries.map((Entry) => Entry && Entry.folder && (Entry.folder.toString ? Entry.folder.toString() : Entry.folder)).filter(Boolean);
  }
  return Options;
};
const LandFileMatch = (Row) => {
  const Match = new FileMatch(URI.parse(Row.resource));
  for (const Entry of Row.matches ?? []) {
    const Preview = Entry.preview ?? "";
    const Columns = Entry.columns && Entry.columns.length ? Entry.columns : [{ start: 0, end: Preview.length }];
    const Ranges = Columns.map((Column) => ({
      startLineNumber: Entry.lineNumber,
      startColumn: Column.start + 1,
      endLineNumber: Entry.lineNumber,
      endColumn: Column.end + 1
    }));
    Match.results.push(new TextSearchMatch(Preview, Ranges.length === 1 ? Ranges[0] : Ranges));
  }
  return Match;
};
const LandSearchProvider = {
  async textSearch(Query, OnProgress) {
    const Rows = await LandInvoke("search:findInFiles", [LandTextQuery(Query), LandTextOptions(Query)]);
    const Results = (Array.isArray(Rows) ? Rows : []).map(LandFileMatch);
    for (const Each of Results) {
      if (OnProgress) {
        OnProgress(Each);
      }
    }
    return { limitHit: false, results: Results, messages: [] };
  },
  async fileSearch(Query) {
    const Include = Query.filePattern || "**/*";
    const Exclude = Query.excludePattern ? Object.keys(Query.excludePattern) : undefined;
    const Rows = await LandInvoke("search:findFiles", [Include, Exclude, Query.maxResults, true, false]);
    const Results = (Array.isArray(Rows) ? Rows : []).map((Entry) => URI.parse(typeof Entry === "string" ? Entry : Entry.path || Entry.resource));
    return { limitHit: false, results: Results };
  },
  async clearCache() {},
  async getAIName() {
    return undefined;
  }
};
let MountainSearchService = class MountainSearchService extends SearchService {
  constructor(modelService, editorService, telemetryService, logService, extensionService, fileService, uriIdentityService) {
    super(modelService, editorService, telemetryService, logService, extensionService, fileService, uriIdentityService);
    this.registerSearchResultProvider(Schemas.file, SearchProviderType.text, LandSearchProvider);
    this.registerSearchResultProvider(Schemas.file, SearchProviderType.file, LandSearchProvider);
  }
};
MountainSearchService = _decorate([
  _decorateParam(0, IModelService),
  _decorateParam(1, IEditorService),
  _decorateParam(2, ITelemetryService),
  _decorateParam(3, ILogService),
  _decorateParam(4, IExtensionService),
  _decorateParam(5, IFileService),
  _decorateParam(6, IUriIdentityService)
], MountainSearchService);
registerSingleton(ISearchService, MountainSearchService, InstantiationType.Delayed);"#;

/// Rewrite the search service module under `Root` to register the Mountain
/// provider.
pub fn Files(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root.join(
		"vs/workbench/services/search/electron-browser/searchService.js",
	);

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		return Report::default();
	};

	if Text.contains(Marker) {
		// The whole module is our replacement; rewrite it when the replacement
		// changed (the live watch updates the tree without a rebuild).
		match Text.trim_end() == Replacement.trim_end() {
			true => {
				return Report { Written:Vec::new(), Unchanged:1 };
			},

			false => {
				if std::fs::write(&Path, Replacement).is_ok() {
					return Report { Written:vec![Path], Unchanged:0 };
				}

				return Report::default();
			},
		}
	}

	if !Text.contains(Original) {
		return Report { Written:Vec::new(), Unchanged:1 };
	}

	let Next = Text.replacen(Original, Replacement, 1);

	if std::fs::write(&Path, Next).is_ok() {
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

		std::fs::write(&Path, Original).expect("write");

		let First = Files(&Dir, false);

		assert_eq!(First.Written.len(), 1, "first pass writes the module");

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
