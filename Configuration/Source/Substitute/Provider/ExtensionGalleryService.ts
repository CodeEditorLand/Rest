// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService.ts: the Mountain-backed extension gallery.
 *
 * @module Substitute/Provider/ExtensionGalleryService
 *
 * ## Contract
 *
 * - Compiled by `Configuration/Build.rs` `Scripts()` to
 *   `OUT_DIR/Substitute/Provider/ExtensionGalleryService.js` and written by
 *   `Substitute::Install` to
 *   `vs/platform/extensionManagement/common/CELGalleryService.js`.
 * - Extends the upstream `AbstractExtensionGalleryService` copied beside it to
 *   `CELNativeExtensionGalleryService.js`, so the workbench's
 *   `WorkbenchExtensionGalleryService` subclass, the compatibility helpers and
 *   the asset/version helpers keep their upstream behaviour.
 * - Overrides the network-facing methods with Mountain's `extensions:*`
 *   handlers: `query` uses `extensions:search` and forwards one options object
 *   (`text`, `pageSize`, `offset`, `sortBy`, `sortOrder`, `category`,
 *   `targetPlatform`, `productVersion`, `compatible`, `preRelease`);
 *   `getExtensions` uses `extensions:query` and forwards
 *   `{ targetPlatform, productVersion, compatible, preRelease, version }` in
 *   argument 2; `download` uses `extensions:download` with
 *   `[id, version, targetPlatform]` plus a trailing options object when no
 *   version is pinned; it copies the returned VSIX to the caller's location
 *   through
 *   `IFileService.copy`; `getManifest` downloads the VSIX and calls
 *   `extensions:getManifest`; `getExtensionsControlManifest` uses
 *   `extensions:getExtensionsControlManifest`.
 * - `MUST` fall back gracefully when the host invoke is absent or a handler
 *   fails: `query` returns an empty pager, `getExtensions` returns `[]`,
 *   `getManifest` returns `null`, and `isEnabled` reports `false` only when no
 *   gallery is configured or no invoke exists (mechanism: `MountainInvoke`
 *   rejection handling and the `isEnabled` check).
 * - `getReadme`/`getChangelog` fetch the resource through the configured
 *   `extensionsGallery.resourceUrlTemplate` with `fetch` and answer `""` on
 *   failure; Mountain exposes no readme/changelog handler.
 * - Re-exports `getBlockingInfo`, `sortExtensionVersions`,
 *   `filterLatestExtensionVersionsForTargetPlatform` and
 *   `getGalleryLinkTemplate` from the native copy so every upstream import of
 *   the replaced module keeps resolving.
 * - Carries the `LAND_SUBSTITUTE_GALLERY` legal-comment marker for idempotent
 *   placement.
 *
 * ## Limits
 *
 * - Mountain's `extensions:query` returns the full version history for a
 *   single identifier and only the primary version per row for multiple
 *   identifiers; `version` is forwarded only when a single identifier is
 *   requested, and `queryAllVersions`/`source` are not accepted by
 *   `extensions:query`.
 * - `query` forwards text, page size, offset, `sortBy`/`sortOrder`/`category`/
 *   `targetPlatform` and the `productVersion`/`compatible`/`preRelease`
 *   options; `exclude`, `source` and `tag:`/`featured` filters are not
 *   accepted by Mountain's `extensions:search`. `sortBy` aliases are
 *   normalised to VS Code `SortBy` spellings (`InstallCount`,
 *   `AverageRating`, `WeightedRating`, `PublisherName`, `Title`,
 *   `LastUpdatedDate`, `PublishedDate`, `NoneOrRelevance`) and `sortOrder` to
 *   `Ascending`/`Descending`; a `category:<value>` term is extracted from the
 *   text and also sent as `category`.
 * - `downloadSignatureArchive` and `reportStatistic` are no-ops: Mountain has
 *   no signature-archive or statistics handler.
 * - `getCoreTranslation` returns `null` (no language-pack asset handler).
 * - `getManifest` caches per `id@version#targetPlatform` for the service's
 *   lifetime; a cleaned download cache is re-fetched by `download` but not by
 *   `getManifest`.
 * - In a process without the Land host invoke (the Node CLI/server consumers
 *   of `ExtensionGalleryServiceWithNoStorageService`), `isEnabled` falls back
 *   to the manifest check while the Mountain-backed methods return empty
 *   results.
 */

/*! LAND_SUBSTITUTE_GALLERY */
import { URI } from "../../../base/common/uri.js";

import { TargetPlatform } from "../../extensions/common/extensions.js";

import { IConfigurationService } from "../../configuration/common/configuration.js";

import { IEnvironmentService } from "../../environment/common/environment.js";

import { IFileService } from "../../files/common/files.js";

import { ILogService } from "../../log/common/log.js";

import { IProductService } from "../../product/common/productService.js";

import { IRequestService } from "../../request/common/request.js";

import { IStorageService } from "../../storage/common/storage.js";

import { ITelemetryService } from "../../telemetry/common/telemetry.js";

import {
	IAllowedExtensionsService,
	isTargetPlatformCompatible,
	toTargetPlatform,
} from "./extensionManagement.js";

import { IExtensionGalleryManifestService } from "./extensionGalleryManifest.js";

import { isEngineValid } from "../../extensions/common/extensionValidator.js";

import {
	AbstractExtensionGalleryService as NativeExtensionGalleryService,
	getBlockingInfo,
	sortExtensionVersions,
	filterLatestExtensionVersionsForTargetPlatform,
	getGalleryLinkTemplate,
} from "./CELNativeExtensionGalleryService.js";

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
				? (desc = Object.getOwnPropertyDescriptor(target, key))

				: desc;

	if (typeof Reflect === "object" && typeof Reflect.decorate === "function") {
		Result = Reflect.decorate(decorators, target, key, desc);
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
							: Each(target, key)) || Result;
			}
		}

		Result = Applied;
	}

	if (Count > 3 && Result) {
		Object.defineProperty(target, key, Result);
	}

	return Result;
}

/** The host invoke function, or `undefined` outside the Land shell. */
const FindInvoke = () => {

	const Land = globalThis;

	if (typeof Land.__LAND_HOST_INVOKE__ === "function") {
		return Land.__LAND_HOST_INVOKE__;
	}

	const Invoke =
		Land.__TAURI_INTERNALS__?.invoke ??
		Land.__TAURI__?.core?.invoke ??
		Land.__TAURI__?.invoke ??
		Land.TAURI?.invoke;

	return typeof Invoke === "function" ? Invoke : undefined;
};

/** Invoke one Mountain method through `MountainIPCInvoke`. */
const MountainInvoke = async (Method, Params) => {

	const Invoke = FindInvoke();

	if (!Invoke) {
		throw new Error(`Mountain IPC unavailable for ${Method}`);
	}

	return await Invoke("MountainIPCInvoke", {
		method: Method,
		params: Params,
	});
};

/** The extension's `publisher.name` identifier, from either shape. */
const IdentifierOf = (Value) => {

	if (!Value) return undefined;

	if (typeof Value === "string") return Value;

	if (typeof Value.id === "string") return Value.id;

	if (typeof Value.identifier?.id === "string") return Value.identifier.id;

	return undefined;
};

/** The gallery item link when the product names an item page. */
const DetailsLink = (ProductService, Identifier, Publisher, Name) => {

	const Template = ProductService?.extensionsGallery?.itemUrl;

	if (typeof Template !== "string" || Template.length === 0) {
		return undefined;
	}

	if (Template.includes("{")) {
		return Template.replace("{publisher}", Publisher).replace(
			"{name}",

			Name,
		);
	}

	return `${Template}?itemName=${encodeURIComponent(Identifier)}`;
};

/** The canonical VS Code `SortBy` spelling for one requested sort, or "". */
const NormalizeSortBy = (SortBy) => {

	if (typeof SortBy !== "string") return "";

	const Key = SortBy.trim().toLowerCase().replace(/[\s_-]/g, "");

	switch (Key) {
		case "installcount":
		case "installs":
		case "downloadcount":
			return "InstallCount";

		case "averagerating":
		case "rating":
			return "AverageRating";

		case "weightedrating":
			return "WeightedRating";

		case "publishername":
		case "publisher":
			return "PublisherName";

		case "lastupdated":
		case "lastupdateddate":
		case "updatedate":
		case "timestamp":
			return "LastUpdatedDate";

		case "extensionname":
		case "title":
		case "name":
			return "Title";

		case "publisheddate":
		case "published":
			return "PublishedDate";

		case "noneorrelevance":
		case "relevance":
			return "NoneOrRelevance";

		default:
			return SortBy.trim();
	}
};

/** The `Ascending`/`Descending` spelling of one requested sort order, or "". */
const NormalizeSortOrder = (SortOrder) => {

	if (typeof SortOrder === "number") {
		if (SortOrder === 1) return "Ascending";

		if (SortOrder === 2) return "Descending";

		return "";
	}

	if (typeof SortOrder === "string") {
		const Key = SortOrder.trim().toLowerCase();

		if (Key === "ascending" || Key === "asc" || Key === "1") {
			return "Ascending";
		}

		if (Key === "descending" || Key === "desc" || Key === "2") {
			return "Descending";
		}
	}

	return "";
};

/** The category named by a `category:<value>` term in search text, or "". */
const CategoryOf = (Text) => {

	if (typeof Text !== "string") return "";

	const Match = Text.match(/\bcategory:("([^"]*)"|([^"]\S*))(\s+|\b|$)/i);

	if (!Match) return "";

	return Match[3] || Match[2] || Match[1] || "";
};

/** The target platform named by one gallery extension envelope, or "". */
const TargetPlatformOf = (Extension) => {

	const Value =
		Extension?.properties?.targetPlatform ?? Extension?.targetPlatform;

	return typeof Value === "string" ? Value : "";
};

/** Whether a version string carries a semver pre-release suffix. */
const VersionIsPreRelease = (Version) => {

	if (typeof Version !== "string" || Version.length === 0) return false;

	return Version.split("+")[0].includes("-");
};

/** The download-cache key for one identifier, version and target platform. */
const DownloadKey = (Identifier, Version, TargetPlatform) =>
	`${Identifier}@${Version || "latest"}#${TargetPlatform || "host"}`;

/**
 * Map one Mountain gallery row (the shape `ExtensionManagement::Gallery`
 * returns) onto the workbench's `IGalleryExtension`.
 */
const ToGalleryExtension = (Raw, ProductService) => {

	if (!Raw || typeof Raw !== "object") return undefined;

	const Identifier = Raw.identifier ?? {};

	const ID =
		typeof Identifier.id === "string"
			? Identifier.id
			: typeof Raw.id === "string"
				? Raw.id
				: undefined;

	if (!ID) return undefined;

	const Parts = ID.split(".");

	const Name =
		typeof Raw.name === "string" && Raw.name.length > 0
			? Raw.name
			: Parts.slice(1).join(".") || ID;

	const Publisher =
		Raw.publisher?.publisherName ||
		Raw.publisher?.displayName ||
		Raw.publisherDisplayName ||
		Parts[0] ||
		"";

	const Versions = Array.isArray(Raw.versions) ? Raw.versions : [];

	const Latest = Versions[0] ?? {};

	const Version =
		typeof Latest.version === "string" ? Latest.version : "";

	const IsPreRelease =
		VersionIsPreRelease(Version) ||
		Raw.preRelease === true ||
		Raw.properties?.isPreReleaseVersion === true;

	const HasPreReleaseVersion =
		Raw.hasPreReleaseVersion === true ||
		Versions.some((Each) => VersionIsPreRelease(Each?.version));

	const HasReleaseVersion =
		Versions.length === 0 ||
		Versions.some(
			(Each) =>
				typeof Each?.version === "string" &&
				Each.version.length > 0 &&
				!VersionIsPreRelease(Each.version),
		);

	const Engine =
		typeof Latest.engine === "string" && Latest.engine.length > 0
			? Latest.engine
			: typeof Raw.engine === "string" && Raw.engine.length > 0
				? Raw.engine
				: typeof Raw.engines?.vscode === "string"
					? Raw.engines.vscode
					: undefined;

	const Platform = toTargetPlatform(
		typeof Latest.targetPlatform === "string"
			? Latest.targetPlatform
			: TargetPlatform.UNIVERSAL,
	);

	const Files = Array.isArray(Latest.files) ? Latest.files : [];

	const Download =
		Files.find(
			(Each) =>
				Each?.assetType ===
				"Microsoft.VisualStudio.Services.VSIXPackage",
		)?.source ||
		Latest.assetUri ||
		Latest.fallbackAssetUri ||
		"";

	const Icon = typeof Raw.iconUrl === "string" ? Raw.iconUrl : "";

	const Published =
		typeof Raw.publishedDate === "number"
			? Raw.publishedDate
			: Date.parse(Raw.publishedDate || "") || 0;

	const Updated =
		typeof Raw.lastUpdated === "number"
			? Raw.lastUpdated
			: Date.parse(Raw.lastUpdated || "") || 0;

	return {
		allTargetPlatforms: [Platform],

		assets: {
			changelog: { fallbackUri: "", uri: "" },

			coreTranslations: [],

			download: { fallbackUri: Download, uri: Download },

			icon: Icon ? { fallbackUri: Icon, uri: Icon } : null,

			license: null,

			// The workbench gates its `getManifest`/`getReadme`/`getChangelog`
			// calls on these assets being present; the provider overrides
			// those methods, so the placeholders only open the gate.
			manifest: { fallbackUri: "", uri: "" },

			readme: { fallbackUri: "", uri: "" },

			repository: null,

			signature: null,
		},

		categories: Array.isArray(Raw.categories) ? Raw.categories : [],

		description: Raw.description || Raw.shortDescription || "",

		detailsLink: DetailsLink(ProductService, ID, Publisher, Name),

		displayName: Raw.displayName || Name,

		hasPreReleaseVersion: HasPreReleaseVersion,

		hasReleaseVersion: HasReleaseVersion,

		identifier: {
			id: ID,

			uuid: typeof Identifier.uuid === "string" ? Identifier.uuid : "",
		},

		installCount: Number(Raw.installCount) || 0,

		isSigned: false,

		lastUpdated: Updated,

		name: Name,

		preview: false,

		private: false,

		properties: {
			engine: Engine,

			isPreReleaseVersion: IsPreRelease,

			targetPlatform: Platform,
		},

		publisher: Publisher,

		publisherDisplayName:
			Raw.publisher?.displayName ||
			Raw.publisherDisplayName ||
			Publisher,

		publisherId: Raw.publisher?.publisherId || Publisher,

		rating: Number(Raw.rating) || 0,

		ratingCount: 0,

		releaseDate: Published,

		tags: Array.isArray(Raw.tags) ? Raw.tags : [],

		type: "gallery",

		version: Version,
	};
};

let AbstractExtensionGalleryService = class AbstractExtensionGalleryService extends NativeExtensionGalleryService {

	constructor(
		storageService,

		requestService,

		logService,

		environmentService,

		telemetryService,

		fileService,

		productService,

		configurationService,

		allowedExtensionsService,

		extensionGalleryManifestService,
	) {
		super(
			storageService,

			requestService,

			logService,

			environmentService,

			telemetryService,

			fileService,

			productService,

			configurationService,

			allowedExtensionsService,

			extensionGalleryManifestService,
		);

		this.landFileService = fileService;

		this.landProductService = productService;

		this.landTelemetryService = telemetryService;

		this.landDownloads = new Map();

		this.landManifests = new Map();
	}

	isEnabled() {
		try {
			const Gallery = this.landProductService?.extensionsGallery;

			const Configured = !!(
				Gallery &&
				(Gallery.serviceUrl || Gallery.itemUrl)
			);

			if (Configured && typeof FindInvoke() === "function") {
				return true;
			}
		} catch {
			// Fall through to the upstream manifest check.
		}

		return super.isEnabled();
	}

	async query(options, token) {
		const Text =
			typeof options?.text === "string" ? options.text : "";

		const PageSize =
			typeof options?.pageSize === "number" && options.pageSize > 0
				? options.pageSize
				: 50;

		const SortBy = NormalizeSortBy(options?.sortBy);

		const SortOrder = NormalizeSortOrder(options?.sortOrder);

		const Category = CategoryOf(Text);

		const TargetPlatform =
			typeof options?.targetPlatform === "string"
				? options.targetPlatform
				: "";

		const ProductVersion =
			options?.productVersion ??
			(typeof this.landProductService?.version === "string"
				? { version: this.landProductService.version }
				: undefined);

		const IncludePreRelease = options?.includePreRelease === true;

		const Search = async (Offset) => {
			try {
				const Result = await MountainInvoke("extensions:search", [
					{
						text: Text,

						pageSize: PageSize,

						offset: Offset,

						sortBy: SortBy,

						sortOrder: SortOrder,

						category: Category,

						targetPlatform: TargetPlatform,

						productVersion: ProductVersion,

						compatible:
							options?.compatible === true,

						preRelease: IncludePreRelease,
					},
				]);

				const Rows = Array.isArray(Result?.galleryExtensions)

					? Result.galleryExtensions
					: [];

				return {
					Items: Rows.map((Each) =>
						ToGalleryExtension(Each, this.landProductService),
					).filter(Boolean),

					Total: Number(Result?.total) || 0,
				};
			} catch {
				return { Items: [], Total: 0 };
			}
		};

		const First = await Search(0);

		return {
			firstPage: First.Items,

			getPage: async (PageIndex) => {
				if (!PageIndex || PageIndex <= 0) {
					return First.Items;
				}

				return (await Search(PageIndex * PageSize)).Items;
			},

			pageSize: PageSize,

			total: First.Total,
		};
	}

	async getExtensions(extensionInfos, arg1, arg2) {
		const Infos = Array.isArray(extensionInfos) ? extensionInfos : [];

		const IDs = Infos.map(IdentifierOf).filter(Boolean);

		if (IDs.length === 0) {
			return [];
		}

		// `arg1` is either the cancellation token or `IExtensionQueryOptions`;
		// a token is the only shape with a boolean `isCancellationRequested`.
		const Options =
			arg1 &&
			typeof arg1 === "object" &&
			typeof arg1.isCancellationRequested !== "boolean"
				? arg1
				: {};

		const TargetPlatform =
			typeof Options.targetPlatform === "string"
				? Options.targetPlatform
				: "";

		const RequestedVersion =
			Infos.length === 1 &&
			typeof Infos[0]?.version === "string"
				? Infos[0].version
				: "";

		const IncludePreRelease = Infos.some(
			(Each) => Each?.preRelease === true,
		);

		try {
			const Result = await MountainInvoke("extensions:query", [
				IDs,

				{
					targetPlatform: TargetPlatform,

					productVersion:
						Options.productVersion ??
						(typeof this.landProductService?.version === "string"
							? { version: this.landProductService.version }
							: undefined),

					compatible:
						Options.compatible === true,

					preRelease: IncludePreRelease,

					version: RequestedVersion,
				},
			]);

			return (Array.isArray(Result) ? Result : [])
				.map((Each) =>
					ToGalleryExtension(Each, this.landProductService),
				)
				.filter(Boolean);
		} catch {
			return [];
		}
	}

	async isExtensionCompatible(
		extension,

		includePreRelease,

		targetPlatform,

		productVersion,
	) {
		const Platforms = Array.isArray(extension?.allTargetPlatforms)

			? extension.allTargetPlatforms
			: [TargetPlatform.UNIVERSAL];

		const Target =
			extension?.properties?.targetPlatform ??
			TargetPlatform.UNIVERSAL;

		if (!isTargetPlatformCompatible(Target, Platforms, targetPlatform)) {
			return false;
		}

		const Engine =
			extension?.properties?.engine ?? extension?.engine ?? undefined;

		const ProductVersion =
			typeof productVersion === "string"
				? productVersion
				: productVersion?.version;

		if (
			typeof Engine === "string" &&
			Engine.length > 0 &&
			typeof ProductVersion === "string" &&
			ProductVersion.length > 0
		) {
			return isEngineValid(
				Engine,
				ProductVersion,
				productVersion?.date,
			);
		}

		return true;
	}

	async getCompatibleExtension(
		extension,

		includePreRelease,

		targetPlatform,

		productVersion,
	) {
		const Compatible = await this.isExtensionCompatible(
			extension,

			includePreRelease,

			targetPlatform,

			productVersion,
		);

		return Compatible ? extension : null;
	}

	async getAllVersions(
		extensionIdentifier,
		includePreRelease,
		targetPlatform,
	) {
		const ID = IdentifierOf(extensionIdentifier);

		if (!ID) return [];

		try {
			const Result = await MountainInvoke("extensions:query", [
				[ID],

				{
					targetPlatform:
						typeof targetPlatform === "string"
							? targetPlatform
							: "",

					preRelease: !!includePreRelease,
				},
			]);

			const Entries = Array.isArray(Result) ? Result : [];

			const Out = [];

			for (const Entry of Entries) {
				for (const Each of Entry.versions ?? []) {
					Out.push({
						date: new Date(
							Number(Entry.lastUpdated) || 0,
						).toISOString(),

						isPreReleaseVersion: VersionIsPreRelease(
							Each.version,
						),

						targetPlatforms: [
							toTargetPlatform(
								Each.targetPlatform ||
									TargetPlatform.UNIVERSAL,
							),
						],

						version: Each.version || "",
					});
				}
			}

			return Out;
		} catch {
			return [];
		}
	}

	async getAllCompatibleVersions(
		extensionIdentifier,

		includePreRelease,

		targetPlatform,
	) {
		const All = await this.getAllVersions(
			extensionIdentifier,

			includePreRelease,

			targetPlatform,
		);

		return All.filter((Each) =>
			Each.targetPlatforms.some((Platform) =>
				isTargetPlatformCompatible(
					Platform,

					Each.targetPlatforms,

					targetPlatform,
				),
			),
		);
	}

	async EnsureDownloaded(Identifier, Version, TargetPlatform, Options) {
		const Key = DownloadKey(Identifier, Version, TargetPlatform);

		if (this.landDownloads.has(Key)) {
			return this.landDownloads.get(Key);
		}

		const Params = [Identifier, Version];

		if (TargetPlatform) {
			Params.push(TargetPlatform);
		}

		if (Options && typeof Options === "object") {
			Params.push(Options);
		}

		const Downloaded = await MountainInvoke(
			"extensions:download",

			Params,
		);

		if (!Downloaded) {
			throw new Error(
				`extensions:download returned no file for ${Identifier}`,
			);
		}

		this.landDownloads.set(Key, Downloaded);

		return Downloaded;
	}

	async download(extension, location, operation) {
		const ID = IdentifierOf(extension);

		if (!ID) {
			throw new Error("extensionGallery: download requires an identifier");
		}

		const Version =
			typeof extension?.version === "string" ? extension.version : "";

		const TargetPlatform = TargetPlatformOf(extension);

		const PreRelease =
			extension?.properties?.isPreReleaseVersion === true ||
			VersionIsPreRelease(Version);

		const Options = Version
			? undefined
			: {
					compatible: true,

					preRelease: PreRelease,

					productVersion: this.landProductService?.version ?? "",
				};

		if (!this.landFileService) {
			throw new Error("extensionGallery: file service unavailable");
		}

		const Source = await this.EnsureDownloaded(
			ID,

			Version,

			TargetPlatform,

			Options,
		);

		try {
			await this.landFileService.copy(
				URI.revive(Source),

				location,

				true,
			);
		} catch (First) {
			// The cache may have been cleaned since the download; fetch once more.
			this.landDownloads.delete(DownloadKey(ID, Version, TargetPlatform));

			const Retry = await this.EnsureDownloaded(
				ID,

				Version,

				TargetPlatform,

				Options,
			);

			await this.landFileService.copy(
				URI.revive(Retry),

				location,

				true,
			);
		}
	}

	async downloadSignatureArchive(extension, location) {
		// Mountain exposes no signature archive handler.
	}

	async reportStatistic(publisher, name, version, type) {
		// Mountain exposes no statistics handler; the workbench treats this as
		// best-effort telemetry.
	}

	async getReadme(extension, token) {
		return await this.FetchText(extension, "README.md");
	}

	async getManifest(extension, token) {
		const ID = IdentifierOf(extension);

		if (!ID) return null;

		const Version =
			typeof extension?.version === "string" ? extension.version : "";

		const TargetPlatform = TargetPlatformOf(extension);

		const Key = DownloadKey(ID, Version, TargetPlatform);

		if (this.landManifests.has(Key)) {
			return this.landManifests.get(Key);
		}

		try {
			const Source = await this.EnsureDownloaded(
				ID,

				Version,

				TargetPlatform,
			);

			const Manifest = await MountainInvoke(
				"extensions:getManifest",

				[Source],
			);

			const Answer = Manifest ?? null;

			this.landManifests.set(Key, Answer);

			return Answer;
		} catch {
			return null;
		}
	}

	async getChangelog(extension, token) {
		return await this.FetchText(extension, "CHANGELOG.md");
	}

	async getCoreTranslation(extension, languageId) {
		return null;
	}

	async getExtensionsControlManifest() {
		try {
			const Manifest = await MountainInvoke(
				"extensions:getExtensionsControlManifest",

				[],
			);

			if (Manifest && typeof Manifest === "object") {
				return Manifest;
			}
		} catch {
			// Fall through to the empty manifest.
		}

		return {
			autoUpdate: {},

			deprecated: {},

			malicious: [],

			search: [],
		};
	}

	async FetchText(extension, Path) {
		try {
			if (typeof fetch !== "function") return "";

			const Template =
				this.landProductService?.extensionsGallery?.resourceUrlTemplate;

			if (typeof Template !== "string" || Template.length === 0) {
				return "";
			}

			const URL = Template.replace(
				"{publisher}",

				encodeURIComponent(extension?.publisher || ""),
			)
				.replace("{name}", encodeURIComponent(extension?.name || ""))
				.replace(
					"{version}",

					encodeURIComponent(extension?.version || ""),
				)
				.replace("{path}", Path);

			const Response = await fetch(URL);

			if (!Response.ok) return "";

			return await Response.text();
		} catch {
			return "";
		}
	}
};

AbstractExtensionGalleryService = _decorate(
	[
		_decorateParam(1, IRequestService),

		_decorateParam(2, ILogService),

		_decorateParam(3, IEnvironmentService),

		_decorateParam(4, ITelemetryService),

		_decorateParam(5, IFileService),

		_decorateParam(6, IProductService),

		_decorateParam(7, IConfigurationService),

		_decorateParam(8, IAllowedExtensionsService),

		_decorateParam(9, IExtensionGalleryManifestService),
	],

	AbstractExtensionGalleryService,
);

let ExtensionGalleryService = class ExtensionGalleryService extends AbstractExtensionGalleryService {

	constructor(
		storageService,

		requestService,

		logService,

		environmentService,

		telemetryService,

		fileService,

		productService,

		configurationService,

		allowedExtensionsService,

		extensionGalleryManifestService,
	) {
		super(
			storageService,

			requestService,

			logService,

			environmentService,

			telemetryService,

			fileService,

			productService,

			configurationService,

			allowedExtensionsService,

			extensionGalleryManifestService,
		);
	}
};

ExtensionGalleryService = _decorate(
	[
		_decorateParam(0, IStorageService),

		_decorateParam(1, IRequestService),

		_decorateParam(2, ILogService),

		_decorateParam(3, IEnvironmentService),

		_decorateParam(4, ITelemetryService),

		_decorateParam(5, IFileService),

		_decorateParam(6, IProductService),

		_decorateParam(7, IConfigurationService),

		_decorateParam(8, IAllowedExtensionsService),

		_decorateParam(9, IExtensionGalleryManifestService),
	],

	ExtensionGalleryService,
);

let ExtensionGalleryServiceWithNoStorageService = class ExtensionGalleryServiceWithNoStorageService extends AbstractExtensionGalleryService {

	constructor(
		requestService,

		logService,

		environmentService,

		telemetryService,

		fileService,

		productService,

		configurationService,

		allowedExtensionsService,

		extensionGalleryManifestService,
	) {
		super(
			undefined,

			requestService,

			logService,

			environmentService,

			telemetryService,

			fileService,

			productService,

			configurationService,

			allowedExtensionsService,

			extensionGalleryManifestService,
		);
	}
};

ExtensionGalleryServiceWithNoStorageService = _decorate(
	[
		_decorateParam(0, IRequestService),

		_decorateParam(1, ILogService),

		_decorateParam(2, IEnvironmentService),

		_decorateParam(3, ITelemetryService),

		_decorateParam(4, IFileService),

		_decorateParam(5, IProductService),

		_decorateParam(6, IConfigurationService),

		_decorateParam(7, IAllowedExtensionsService),

		_decorateParam(8, IExtensionGalleryManifestService),
	],

	ExtensionGalleryServiceWithNoStorageService,
);

export {
	AbstractExtensionGalleryService,
	ExtensionGalleryService,
	ExtensionGalleryServiceWithNoStorageService,
	getBlockingInfo,
	sortExtensionVersions,
	filterLatestExtensionVersionsForTargetPlatform,
	getGalleryLinkTemplate,
};
