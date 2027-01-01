// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Search/Service.ts: the Mountain-backed search-service module for `Rewrite::Search`.
 *
 * @module Search/Service
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Rewrite()` into
 *   `OUT_DIR/Rewrite/Search/Service.js`; `Rewrite::Pass::Search::Files`
 *   replaces both upstream search registration modules on a `LandHost` build
 *   (`Flavor::ServiceOwner::Of_Process`: the Tauri-rendered workbench) -
 *   (`electron-browser/searchService.js` and `browser/searchService.js`) - with
 *   this one compiled module, or rewrites either module when an earlier
 *   replacement differs. The electron-browser and browser flavours therefore
 *   share the same Mountain-backed provider bytes. The Node server, the
 *   server-served `Remote` and `Headless` routes and the Browser/Node shells
 *   (`StockUpstream`) keep the upstream `RemoteSearchService`; this shim is
 *   never installed there and a stock tree carrying its marker is refused.
 * - Registers `ISearchService` as `MountainSearchService`, a `SearchService`
 *   subclass that always registers `LandSearchProvider` for `Schemas.file`
 *   file and text search calling Mountain's `search:findFiles` /
 *   `search:findInFiles` through `MountainIPCInvoke`. Mountain's Rust search
 *   host boundary (`SearchProvider` + `SearchRouter` `search:*` handlers) is
 *   the single owner of `file`-scheme file/text search in the Land-host
 *   workbench; `TierSearch=Mountain` routes `search:*` to it. The Node server
 *   keeps the stock upstream search service, so find-files/find-in-files use
 *   the stock workbench and extension-host path there.
 * - OwnerGate: `MountainSearchService.registerSearchResultProvider` refuses
 *   any provider other than `LandSearchProvider` for `Schemas.file` file/text
 *   search. The stock ext host's built-in `NativeExtHostSearch` provider
 *   registers for the same scheme/type through `MainThreadSearch`; it is a
 *   parallel owner and its registration is ignored (returns a no-op
 *   disposable). Extension search providers for other schemes and AI text
 *   search (provider type 2) remain stock-owned and register unchanged.
 * - `textSearch` passes `clientID` in the options object, subscribes to
 *   `sky://search/progress` through the host `Listen` seam, and forwards
 *   undelivered files to `OnProgress`; it maps Mountain's per-file hits
 *   (`resource`, `matches[].preview`, 1-based `lineNumber`, 0-based
 *   `columns`/`captures`, `contextBefore`/`contextAfter`) to workbench
 *   `IFileMatch` rows with 0-based `source`/`preview` `rangeLocations` and
 *   returns `{ limitHit, messages, results }`.
 * - `fileSearch` fans out one `search:findFiles` call per folder root
 *   (`folderQueries[].folder`) and include glob (`**` plus `/*<filePattern>*`,
 *   `includePattern` keys, or `**`), using a `{ base, pattern }`
 *   RelativePattern for folder roots, merges/deduplicates the URI lists and
 *   returns `IFileMatch` `{ resource }` rows plus `limitHit`.
 * - Folder query flags (`disregardIgnoreFiles`, `disregardGlobalIgnoreFiles`,
 *   `disregardParentIgnoreFiles`, `ignoreSymlinks`) map to
 *   `useIgnoreFiles`, `useGlobalIgnoreFiles`, `useParentIgnoreFiles` and
 *   `followSymlinks`; `surroundingContext` maps to
 *   `beforeContext`/`afterContext`; `maxFileSize` is forwarded.
 * - `clearCache()` calls Mountain's `search:clearCache` so the host's
 *   find-files cache is dropped alongside VS Code's own search cache.
 * - Every `search:findInFiles`/`search:findFiles`/`search:clearCache` call
 *   carries a fresh `wind-<salt>-<n>` correlation id; a provider token that is
 *   cancelled after the call is sent sends a `MountainIPCReceiveMessage`
 *   `Cancel` envelope for that id on channel `wind` and rejects the provider
 *   call, so Mountain aborts the search task and flips the ripgrep
 *   cancellation flag bound to the search id (`IPC::Cancellation`). An
 *   already-cancelled token rejects without sending anything.
 * - Carries the `LAND_SEARCH_PROVIDER` marker comment `Rewrite::Search`
 *   checks for idempotence.
 *
 * ## Limits
 *
 * - Whole-module replacement: the class is decorated with the compiled
 *   `_decorate` / `_decorateParam` helpers it carries, so no runtime helper
 *   import is needed.
 * - Cancellation is cooperative: Mountain stops at its next boundary and the
 *   provider call rejects; results already delivered through `OnProgress` stay
 *   delivered. A cancellation observed after the request settled is ignored.
 * - Mountain owns `file`-scheme file/text search only; other schemes rely on
 *   stock extension search providers and AI text search (type 2) is stock-owned.
 * - Mountain columns are Unicode scalar offsets while VS Code columns are UTF-16
 *   code units; non-BMP characters can shift highlight columns (approximation).
 * - `limitHit` is derived from the returned file count against `maxResults`;
 *   Mountain returns a bare array without limit/message metadata.
 * - Installed only on the Land host; the shim calls `__LAND_HOST__` through
 *   `MountainIPCInvoke`/`Listen` and reports `Mountain IPC unavailable` when the
 *   Tauri/Sky host bridge is absent. Server variants never load it.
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

/** Monotonic counter for the correlation ids this module mints. */
let LandCorrelationCounter = 0;

/** Per-document salt so a stale cancel cannot name a fresh request after reload. */
const LandCorrelationSalt = (() => {
	try {
		const Bytes = new Uint8Array(4);

		crypto.getRandomValues(Bytes);

		return Array.from(Bytes, (Each) =>
			Each.toString(16).padStart(2, "0"),
		).join("");
	} catch {
		return Math.random().toString(16).slice(2, 10);
	}
})();

/** Mint the next `wind-<salt>-<n>` correlation id. */
const NextLandCorrelation = () =>
	`wind-${LandCorrelationSalt}-${++LandCorrelationCounter}`;

/** The host invoke function installed by the route's bridge, or `undefined` before install. */
const LandHostInvoke = () => {
	const Host = globalThis;

	const Bridge = Host.__LAND_HOST__;

	if (Bridge && typeof Bridge.Invoke === "function") {
		return Bridge.Invoke;
	}

	return typeof Host.__LAND_HOST_INVOKE__ === "function"
		? Host.__LAND_HOST_INVOKE__
		: undefined;
};

/** Send a `Cancel` envelope for one correlation id; never awaits or throws. */
const EmitLandCancel = (CorrelationID, Reason) => {
	try {
		const Invoke = LandHostInvoke();

		if (typeof Invoke !== "function") return;

		void Invoke("MountainIPCReceiveMessage", {
			message: {
				channel: "wind",

				data: {
					CorrelationID: CorrelationID,

					Kind: "Cancel",

					Reason,

					Type: "cancel",
				},

				sender: "wind",

				timestamp: Date.now(),
			},
		}).catch(() => {});
	} catch {
		/* a cancel must never delay the rejection it accompanies */
	}
};

/** Rejection shape for a provider call abandoned through its token. */
const LandCancelled = () => {
	const Error = new Error("Search cancelled");

	Error.name = "Canceled";

	return Error;
};

/**
 * Invoke one Mountain method under a fresh correlation id. When `Token` fires
 * before the reply, a cancel envelope names the id and the promise rejects.
 */
const LandInvoke = (Method, Params, Token) => {
	const Invoke = LandHostInvoke();

	if (typeof Invoke !== "function") {
		return Promise.reject(new Error("Mountain IPC unavailable"));
	}

	const CorrelationID = NextLandCorrelation();

	const Send = () =>
		Invoke("MountainIPCInvoke", {
			correlationID: CorrelationID,

			method: Method,

			params: Params,
		});

	const Cancellation = Token && typeof Token === "object" ? Token : undefined;

	if (
		Cancellation &&
		typeof Cancellation.isCancellationRequested === "boolean" &&
		Cancellation.isCancellationRequested
	) {
		// Nothing left the process, so there is nothing to cancel downstream.
		return Promise.reject(LandCancelled());
	}

	if (
		!Cancellation ||
		typeof Cancellation.onCancellationRequested !== "function"
	) {
		return Send();
	}

	return new Promise((Resolve, Reject) => {
		let Settled = false;

		let Subscription;

		const Settle = (Outcome) => {
			if (Settled) return;

			Settled = true;

			try {
				Subscription?.dispose?.();
			} catch {
				/* swallow */
			}

			if (Outcome.Cancelled) {
				EmitLandCancel(CorrelationID, "cancelled");

				Reject(LandCancelled());
			} else if (Outcome.Error) {
				Reject(Outcome.Error);
			} else {
				Resolve(Outcome.Value);
			}
		};

		try {
			Subscription = Cancellation.onCancellationRequested(() =>
				Settle({ Cancelled: true }),
			);
		} catch {
			Subscription = undefined;
		}

		Send().then(
			(Value) => Settle({ Value }),

			(Error) => Settle({ Error }),
		);
	});
};

const LandFolderFlags = (Query) => {
	const Folder = Array.isArray(Query?.folderQueries)
		? Query.folderQueries[0]
		: undefined;

	return {
		followSymlinks: !(Folder?.ignoreSymlinks === true),

		useGlobalIgnoreFiles: Folder?.disregardGlobalIgnoreFiles !== true,

		useIgnoreFiles: Folder?.disregardIgnoreFiles !== true,

		useParentIgnoreFiles: Folder?.disregardParentIgnoreFiles !== true,
	};
};

const LandFolderRoots = (Query) => {
	const Listed = Array.isArray(Query?.folderQueries)
		? Query.folderQueries.map((Each) => Each?.folder)
		: [];

	const Raw =
		Listed.length > 0 ? Listed : Query?.folder ? [Query.folder] : [];

	const Roots = [];

	for (const Folder of Raw) {
		if (!Folder) continue;

		const Root =
			typeof Folder === "string"
				? Folder
				: Folder.toString
					? Folder.toString()
					: Folder.fsPath || Folder.path || "";

		if (Root && !Roots.includes(Root)) Roots.push(Root);
	}

	return Roots;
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

const LandTextOptions = (Query, ClientID) => {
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

	if (typeof Query.maxFileSize === "number") {
		Options.maxFileSize = Query.maxFileSize;
	}

	const Surrounding =
		typeof Query.surroundingContext === "number"
			? Query.surroundingContext
			: undefined;

	const Before =
		typeof Query.beforeContext === "number"
			? Query.beforeContext
			: Surrounding;

	const After =
		typeof Query.afterContext === "number"
			? Query.afterContext
			: Surrounding;

	if (typeof Before === "number" && Before > 0) {
		Options.beforeContext = Before;
	}

	if (typeof After === "number" && After > 0) {
		Options.afterContext = After;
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

	const Flags = LandFolderFlags(Query);

	Options.useIgnoreFiles = Flags.useIgnoreFiles;

	Options.useGlobalIgnoreFiles = Flags.useGlobalIgnoreFiles;

	Options.useParentIgnoreFiles = Flags.useParentIgnoreFiles;

	Options.followSymlinks = Flags.followSymlinks;

	if (ClientID) {
		Options.clientID = ClientID;
	}

	return Options;
};

/**
 * Map one Mountain per-file hit to the workbench `IFileMatch` shape.
 * Mountain returns 1-based `lineNumber`, 0-based `columns`/`captures` and
 * optional context lines; the workbench `MatchImpl` reads 0-based
 * `source`/`preview` range locations.
 */
const LandFileMatch = (Row) => {
	const Match = new FileMatch(URI.parse(String(Row.resource)));

	for (const Entry of Row.matches ?? []) {
		const Preview = String(Entry.preview ?? "");

		const SourceLine = Math.max(0, Number(Entry.lineNumber ?? 1) - 1);

		const ContextBefore = Array.isArray(Entry.contextBefore)
			? Entry.contextBefore.map((Each) => String(Each ?? ""))
			: [];

		const ContextAfter = Array.isArray(Entry.contextAfter)
			? Entry.contextAfter.map((Each) => String(Each ?? ""))
			: [];

		const HasContext = ContextBefore.length > 0 || ContextAfter.length > 0;

		const PreviewText = HasContext
			? [...ContextBefore, Preview, ...ContextAfter].join("\n")
			: Preview;

		const PreviewLine = ContextBefore.length;

		const Columns = Array.isArray(Entry.columns)
			? Entry.columns.map((Column) => ({
					end: Number(Column?.end ?? 0),
					start: Number(Column?.start ?? 0),
				}))
			: [];

		const Captures = Array.isArray(Entry.captures)
			? Entry.captures.map((Capture) => ({
					end: Number(Capture?.end ?? 0),
					start: Number(Capture?.start ?? 0),
				}))
			: [];

		const Ranges = [...Columns, ...Captures];

		const RangeLocations =
			Ranges.length > 0
				? Ranges.map((Column) => ({
						preview: {
							endColumn: Column.end,
							endLineNumber: PreviewLine,
							startColumn: Column.start,
							startLineNumber: PreviewLine,
						},
						source: {
							endColumn: Column.end,
							endLineNumber: SourceLine,
							startColumn: Column.start,
							startLineNumber: SourceLine,
						},
					}))
				: [
						{
							preview: {
								endColumn: Preview.length,

								endLineNumber: PreviewLine,

								startColumn: 0,

								startLineNumber: PreviewLine,
							},

							source: {
								endColumn: Preview.length,

								endLineNumber: SourceLine,

								startColumn: 0,

								startLineNumber: SourceLine,
							},
						},
					];

		Match.results.push({
			previewText: PreviewText,
			rangeLocations: RangeLocations,
		});
	}

	return Match;
};

let LandSearchClientCounter = 0;

const NextLandSearchClient = () => `search-land-${++LandSearchClientCounter}`;

/** Subscribe to Mountain's `sky://search/progress` batches for one client id. */
const LandSubscribeProgress = async (ClientID, OnProgress) => {
	const Host = globalThis;

	const Bridge = Host.__LAND_HOST__;

	if (
		!Bridge ||
		typeof Bridge.Listen !== "function" ||
		typeof OnProgress !== "function"
	) {
		return null;
	}

	const Delivered = new Set();

	const Result = await Bridge.Listen("sky://search/progress", (Event) => {
		const Payload =
			Event && typeof Event === "object" && "payload" in Event
				? Event.payload
				: Event;

		if (
			String(Payload?.clientID ?? "") !== ClientID ||
			!Array.isArray(Payload?.files)
		) {
			return;
		}

		for (const Hit of Payload.files) {
			const Key = String(Hit?.resource ?? "");

			if (!Key || Delivered.has(Key)) continue;

			Delivered.add(Key);

			try {
				OnProgress(LandFileMatch(Hit));
			} catch (ProgressError) {
				void ProgressError;
			}
		}
	}).then(
		(Unlisten) => (typeof Unlisten === "function" ? Unlisten : null),

		() => null,
	);

	return Result ? { Delivered, Unlisten: Result } : null;
};

const LandSearchProvider = {
	async textSearch(Query, OnProgress, Token) {
		const ClientID = NextLandSearchClient();

		const Progress = await LandSubscribeProgress(ClientID, OnProgress);

		try {
			const Rows = await LandInvoke(
				"search:findInFiles",

				[LandTextQuery(Query), LandTextOptions(Query, ClientID)],

				Token,
			);

			const Results = (Array.isArray(Rows) ? Rows : []).map(
				LandFileMatch,
			);

			for (const Each of Results) {
				const Key = String(Each.resource?.toString?.() ?? "");

				if (Progress?.Delivered?.has(Key)) continue;

				if (OnProgress) {
					try {
						OnProgress(Each);
					} catch (ProgressError) {
						void ProgressError;
					}
				}
			}

			const MaxResults =
				typeof Query?.maxResults === "number"
					? Query.maxResults
					: 10000;

			return {
				limitHit: Results.length >= MaxResults,

				messages: [],

				results: Results,
			};
		} finally {
			if (Progress?.Unlisten) {
				Progress.Unlisten();
			}
		}
	},

	async fileSearch(Query, Token) {
		const Raw = String(Query?.filePattern ?? "").trim();

		const Folders = LandFolderRoots(Query);

		const IncludePatterns = Object.keys(Query?.includePattern ?? {}).filter(
			(Key) => Query.includePattern[Key] !== false,
		);

		const ExcludePatterns = Object.keys(Query?.excludePattern ?? {}).filter(
			(Key) => Query.excludePattern[Key] !== false,
		);

		const Globs = Raw
			? [`**/*${Raw}*`]
			: IncludePatterns.length > 0
				? IncludePatterns
				: ["**"];

		const MaxResults =
			typeof Query?.maxResults === "number" ? Query.maxResults : 20000;

		const Flags = LandFolderFlags(Query);

		const Targets = Folders.length > 0 ? Folders : [null];

		const Lists = await Promise.all(
			Targets.flatMap((FolderRoot) =>
				Globs.map((Glob) =>
					LandInvoke(
						"search:findFiles",

						[
							FolderRoot
								? { base: FolderRoot, pattern: Glob }
								: Glob,

							ExcludePatterns.length > 0 ? ExcludePatterns : null,

							MaxResults,

							Flags.useIgnoreFiles,

							Flags.followSymlinks,
						],

						Token,
					).then(
						(Rows) => (Array.isArray(Rows) ? Rows : []),

						() => [],
					),
				),
			),
		);

		const Seen = new Set();

		const Merged = [];

		for (const List of Lists) {
			for (const Entry of List) {
				const UriText =
					typeof Entry === "string"
						? Entry
						: String(Entry?.resource ?? Entry?.path ?? "");

				if (!UriText || Seen.has(UriText)) continue;

				Seen.add(UriText);

				Merged.push(UriText);
			}
		}

		const Results = Merged.slice(0, MaxResults).map((UriText) => ({
			resource: URI.parse(UriText),
		}));

		return {
			limitHit:
				Merged.length >= MaxResults ||
				Lists.some((List) => List.length >= MaxResults),

			messages: [],

			results: Results,
		};
	},

	async clearCache() {
		try {
			await LandInvoke("search:clearCache", []);
		} catch (Error) {
			void Error;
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

	/**
	 * OwnerGate: Mountain's Rust search host boundary is the single owner of
	 * `file`-scheme file/text search. The stock ext host's built-in
	 * `NativeExtHostSearch` provider registers through `MainThreadSearch`
	 * for the same scheme/type; it is a parallel owner and is refused here.
	 * Extension providers for other schemes and AI text search (type 2) stay
	 * stock-owned and pass through unchanged.
	 */
	registerSearchResultProvider(scheme, type, provider) {
		if (
			scheme === Schemas.file &&
			(type === SearchProviderType.file ||
				type === SearchProviderType.text) &&
			provider !== LandSearchProvider
		) {
			return { dispose() {} };
		}

		return super.registerSearchResultProvider(scheme, type, provider);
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
