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
 *   replaces both upstream search registration modules
 *   (`electron-browser/searchService.js` and `browser/searchService.js`) with
 *   this one compiled module, or rewrites either module when an earlier
 *   replacement differs. The electron-browser and browser flavours therefore
 *   share the same Mountain-backed provider bytes.
 * - Registers `ISearchService` as `MountainSearchService`, a `SearchService`
 *   subclass that registers `file` and `text` providers on `Schemas.file`
 *   calling Mountain's `search:findFiles` / `search:findInFiles` through
 *   `MountainIPCInvoke`, but only when no native extension host owns search.
 * - `NativeExtensionHostOwnsSearch()` reads
 *   `globalThis.__LAND_EXTHOST_NATIVE_RPC__ === true` (Wind sets it when the
 *   Cocoon-backed extension-host port is installed). In that native mode the
 *   stock node extension host (`NativeExtHostSearch`) registers the `file`
 *   scheme file/text providers through the stock renderer's
 *   `MainThreadSearch` customer, so the Mountain provider is not registered
 *   and the stock search service is the single owner; routes without the
 *   extension host keep the Mountain fallback and the `TierSearch=Mountain`
 *   IPC handlers.
 * - Maps Mountain's `FileMatch` rows (`resource`, `matches[].preview`,
 *   `lineNumber`, 0-based `columns`) to VS Code's `FileMatch` /
 *   `TextSearchMatch` (`rangeLocations` with 1-based columns), maps the
 *   `includePattern`/`excludePattern` glob maps to Mountain's include/exclude
 *   string arrays, and returns
 *   `{ limitHit, results, messages }` from `textSearch` and
 *   `{ limitHit, results }` from `fileSearch`.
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
	async textSearch(Query, OnProgress, Token) {
		const Rows = await LandInvoke(
			"search:findInFiles",

			[LandTextQuery(Query), LandTextOptions(Query)],

			Token,
		);

		const Results = (Array.isArray(Rows) ? Rows : []).map(LandFileMatch);

		for (const Each of Results) {
			if (OnProgress) {
				OnProgress(Each);
			}
		}

		return { limitHit: false, messages: [], results: Results };
	},

	async fileSearch(Query, Token) {
		const Rows = await LandInvoke(
			"search:findFiles",

			[
				Query.filePattern || "**/*",

				Query.excludePattern
					? Object.keys(Query.excludePattern)
					: undefined,

				Query.maxResults,

				true,

				false,
			],

			Token,
		);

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

/** Whether the stock Cocoon extension host owns the workbench search service. */
const NativeExtensionHostOwnsSearch = () => {
	const Host = globalThis;

	return Host.__LAND_EXTHOST_NATIVE_RPC__ === true;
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

		// Native extension-host RPC: the stock node extension host registers the
		// `file` scheme file/text providers through `MainThreadSearch`
		// (`$enableExtensionHostSearch` -> `NativeExtHostSearch`), so the stock
		// search service is the single owner. The Mountain provider stays the
		// fallback for routes without the Cocoon extension host.
		if (!NativeExtensionHostOwnsSearch()) {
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
