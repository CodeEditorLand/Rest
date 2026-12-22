// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Search/Service.ts: the Mountain-backed search-service module for `Rewrite::Search`.
 *
 * @module Search/Service
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Rewrite()` into
 *   `OUT_DIR/Rewrite/Search/Service.js`; `Search.rs` includes that output and
 *   splices it in place of `Search/Registration.ts` (or rewrites the module
 *   when an earlier replacement differs).
 * - Registers `ISearchService` as `MountainSearchService`, a `SearchService`
 *   subclass that registers `file` and `text` providers on `Schemas.file`
 *   calling Mountain's `search:findFiles` / `search:findInFiles` through
 *   `MountainIPCInvoke`.
 * - Maps Mountain's `FileMatch` rows (`resource`, `matches[].preview`,
 *   `lineNumber`, 0-based `columns`) to VS Code's `FileMatch` /
 *   `TextSearchMatch` (`rangeLocations` with 1-based columns), maps the
 *   `includePattern`/`excludePattern` glob maps to Mountain's include/exclude
 *   string arrays, and returns
 *   `{ limitHit, results, messages }` from `textSearch` and
 *   `{ limitHit, results }` from `fileSearch`.
 * - `clearCache()` calls Mountain's `search:clearCache` so the host's
 *   find-files cache is dropped alongside VS Code's own search cache.
 * - Carries the `LAND_SEARCH_PROVIDER` marker comment `Rewrite::Search`
 *   checks for idempotence.
 *
 * ## Limits
 *
 * - Whole-module replacement: the class is decorated with the compiled
 *   `_decorate` / `_decorateParam` helpers it carries, so no runtime helper
 *   import is needed.
 * - Cancellation is not forwarded (`search:cancel` needs Mountain's internal
 *   search id); an aborted query still resolves.
 * - Only the `file` scheme is served; other schemes have no provider.
 */

/*! LAND_SEARCH_PROVIDER */
import { Schemas } from "../../../../base/common/network.js";

import { URI } from "../../../../base/common/uri.js";

import { IModelService } from "../../../../editor/common/services/model.js";

import { IFileService } from "../../../../platform/files/common/files.js";

import {
	InstantiationType,
	registerSingleton,
} from "../../../../platform/instantiation/common/extensions.js";

import { ILogService } from "../../../../platform/log/common/log.js";

import { ITelemetryService } from "../../../../platform/telemetry/common/telemetry.js";

import { IUriIdentityService } from "../../../../platform/uriIdentity/common/uriIdentity.js";

import { IEditorService } from "../../editor/common/editorService.js";

import { IExtensionService } from "../../extensions/common/extensions.js";

import {
	FileMatch,
	ISearchService,
	SearchProviderType,
	TextSearchMatch,
} from "../common/search.js";

import { SearchService } from "../common/searchService.js";

function _decorateParam(paramIndex, decorator) {

	return function (target, key) {
		decorator(target, key, paramIndex);
	};
}

function _decorate(decorators, target, key, desc) {

	const Count = arguments.length;

	let Result =
		Count < 3
			? target
			: desc === null
				? (desc = Object.getOwnPropertyDescriptor(
						target,

						key,
					))

				: desc;

	if (typeof Reflect === "object" && typeof Reflect.decorate === "function") {
		Result = Reflect.decorate(
			decorators,

			target,

			key,

			desc,
		);
	} else {
		let Applied;

		for (let Index = decorators.length - 1; Index >= 0; Index--) {
			const Each = decorators[Index];

			if (Each) {
				Applied =
					(Count < 3
						? Each(Result)
						: Count > 3
							? Each(target, key, Result)
							: Each(
									target,

									key,
								)) || Result;
			}
		}

		Result = Applied;
	}

	if (Count > 3 && Result) {
		Object.defineProperty(
			target,

			key,

			Result,
		);
	}

	return Result;
}

const LandInvoke = (Method, Params) => {

	const Invoke =
		window.__TAURI_INTERNALS__?.invoke ??
		window.__TAURI__?.core?.invoke ??
		window.__TAURI__?.invoke;

	if (typeof Invoke !== "function") {
		return Promise.reject(new Error("Mountain IPC unavailable"));
	}

	return Invoke("MountainIPCInvoke", { method: Method, params: Params });
};

const LandTextQuery = (Query) => {

	const Pattern =
		typeof Query.contentPattern === "string"
			? { pattern: Query.contentPattern }

			: Query.contentPattern || {};

	return {
		isCaseSensitive: !!(Pattern.isCaseSensitive ?? Query.isCaseSensitive),

		isMultiline: !!(Pattern.isMultiline ?? Query.isMultiline),

		isRegExp: !!(Pattern.isRegExp ?? Query.isRegExp),

		isWordMatch: !!(Pattern.isWordMatch ?? Query.isWordMatch),

		pattern: Pattern.pattern ?? Query.content ?? Query.pattern ?? "",
	};
};

const LandTextOptions = (Query) => {

	const Options = {};

	const GlobKeys = (Expression) => {
		if (!Expression || typeof Expression !== "object") return [];

		return Object.keys(Expression).filter(
			(Key) => Expression[Key] !== false,
		);
	};

	if (Query.includePattern) {
		const Include = GlobKeys(Query.includePattern);

		if (Include.length) {
			Options.include = Include;
		}
	}

	if (Query.excludePattern) {
		const Exclude = GlobKeys(Query.excludePattern);

		if (Exclude.length) {
			Options.exclude = Exclude;
		}
	}

	if (typeof Query.maxResults === "number") {
		Options.maxResults = Query.maxResults;
	}

	if (Array.isArray(Query.folderQueries) && Query.folderQueries.length) {
		Options.folders = Query.folderQueries
			.map(
				(Entry) =>
					Entry &&
					Entry.folder &&
					(Entry.folder.toString
						? Entry.folder.toString()
						: Entry.folder),
			)
			.filter(Boolean);
	}

	return Options;
};

const LandFileMatch = (Row) => {

	const Match = new FileMatch(URI.parse(Row.resource));

	for (const Entry of Row.matches ?? []) {
		const Preview = Entry.preview ?? "";

		const Ranges = (
			Entry.columns && Entry.columns.length
				? Entry.columns
				: [{ end: Preview.length, start: 0 }]
		).map((Column) => ({
			endColumn: Column.end + 1,
			endLineNumber: Entry.lineNumber,
			startColumn: Column.start + 1,
			startLineNumber: Entry.lineNumber,
		}));

		Match.results.push(
			new TextSearchMatch(
				Preview,

				Ranges.length === 1 ? Ranges[0] : Ranges,
			),
		);
	}

	return Match;
};

const LandSearchProvider = {

	async textSearch(Query, OnProgress) {
		const Rows = await LandInvoke("search:findInFiles", [
			LandTextQuery(Query),

			LandTextOptions(Query),
		]);

		const Results = (Array.isArray(Rows) ? Rows : []).map(LandFileMatch);

		for (const Each of Results) {
			if (OnProgress) {
				OnProgress(Each);
			}
		}

		return { limitHit: false, messages: [], results: Results };
	},

	async fileSearch(Query) {
		const Rows = await LandInvoke("search:findFiles", [
			Query.filePattern || "**/*",

			Query.excludePattern
				? Object.keys(Query.excludePattern)
				: undefined,

			Query.maxResults,

			true,

			false,
		]);

		return {
			limitHit: false,

			results: (Array.isArray(Rows) ? Rows : []).map((Entry) =>
				URI.parse(
					typeof Entry === "string"
						? Entry
						: Entry.path || Entry.resource,
				),
			),
		};
	},

	async clearCache() {
		try {
			await LandInvoke("search:clearCache", []);
		} catch (error) {
			// Cache clearing is best-effort; a missing host handler must not
			// reject the workbench's search reset.
		}
	},

	async getAIName() {
		return undefined;
	},
};

let MountainSearchService = class MountainSearchService extends SearchService {

	constructor(
		modelService,

		editorService,

		telemetryService,

		logService,

		extensionService,

		fileService,

		uriIdentityService,
	) {
		super(
			modelService,

			editorService,

			telemetryService,

			logService,

			extensionService,

			fileService,

			uriIdentityService,
		);

		this.registerSearchResultProvider(
			Schemas.file,

			SearchProviderType.text,

			LandSearchProvider,
		);

		this.registerSearchResultProvider(
			Schemas.file,

			SearchProviderType.file,

			LandSearchProvider,
		);
	}
};

MountainSearchService = _decorate(
	[
		_decorateParam(0, IModelService),

		_decorateParam(1, IEditorService),

		_decorateParam(2, ITelemetryService),

		_decorateParam(3, ILogService),

		_decorateParam(4, IExtensionService),

		_decorateParam(5, IFileService),

		_decorateParam(6, IUriIdentityService),
	],

	MountainSearchService,
);

registerSingleton(
	ISearchService,

	MountainSearchService,

	InstantiationType.Delayed,
);
