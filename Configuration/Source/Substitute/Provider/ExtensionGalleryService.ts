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
 *   `targetPlatform`, `productVersion`, `compatible`, `preRelease`, `exclude`,
 *   `source`);
 *   `getExtensions` uses `extensions:query` and forwards
 *   `{ targetPlatform, productVersion, compatible, preRelease, version,
 *   queryAllVersions, source, includeBlockedVersions }` in argument 2; when
 *   `queryAllVersions` is true and more than one identifier is requested, it
 *   queries each identifier separately (Mountain's single-identifier form
 *   returns the full version history) and concatenates the rows; `download`
 *   uses `extensions:download` with
 *   `[id, version, targetPlatform]` plus a trailing options object when no
 *   version is pinned; it copies the returned VSIX to the caller's location
 *   through
 *   `IFileService.copy`; `getManifest` downloads the VSIX and calls
 *   `extensions:getManifest`; `getExtensionsControlManifest` uses
 *   `extensions:getExtensionsControlManifest`.
 * - `MUST` keep upstream behaviour when the host invoke is absent (browser
 *   unit tests, Node CLI, or any non-hosted consumer): every overridden
 *   network method delegates to the copied upstream implementation
 *   (`super.query`, `super.getExtensions`, `super.getManifest`, ...), so the
 *   caller's `IRequestService`, marketplace deprecation parsing, control
 *   manifest and authorization rules run unchanged.
 * - `MUST` fall back gracefully when a handler fails while the host invoke is
 *   installed: `query` returns an empty pager, `getExtensions` returns `[]`,
 *   `getManifest` returns `null`, and `isEnabled` reports `true` whenever the
 *   Land host invoke is installed (Mountain serves the gallery routes
 *   independently of `product.json`); only a host without the invoke falls
 *   back to the upstream manifest check (mechanism: `MountainInvoke` rejection
 *   handling and the `isEnabled` check).
 * - `getReadme`/`getChangelog` fetch the resource through the configured
 *   `extensionsGallery.resourceUrlTemplate` with `fetch`, abort the request
 *   when the caller's cancellation token fires, and answer `""` on failure or
 *   cancellation. When the product carries no `resourceUrlTemplate` (or the
 *   direct fetch fails) they fall back to Mountain's
 *   `extensionGallery:getReadme`/`extensionGallery:getChangelog` routes, which
 *   read the registry's Open VSX file endpoint even without a product gallery
 *   object. A cancelled token answers `""` without calling either path.
 * - `isSigned` and `assets.signature` are derived from the version row's
 *   `Microsoft.VisualStudio.Services.VsixSignature` file asset (or the raw
 *   `signature`/`isSigned` fields); `assets.coreTranslations` is derived from
 *   the row's `Microsoft.VisualStudio.Code.Translation.<LOCALE>` file assets.
 *   `downloadSignatureArchive` fetches the signature asset URL and writes the
 *   bytes through `IFileService.writeFile`; it throws `No signature asset
 *   found` when the extension carries no signature asset. Both asset fetches
 *   accept an optional `CancellationToken` and abort after a 30 s timeout.
 * - `getCoreTranslation` fetches the matching locale's translation asset URL
 *   and parses the JSON body, answering `null` when the asset is absent or the
 *   fetch/parse fails.
 * - `detailsLink` uses the product's `extensionsGallery.itemUrl` when present,
 *   else the build-generated `globalThis.__LAND_EXTENSIONS_GALLERY__.itemUrl`
 *   (the boot `Backfill` fragment publishes the `const __LandGallery` Rest's
 *   build emits from the single authored `Element/Sky/Public/product.json`),
 *   else the editor's own `vscode:extension/<id>` URI. No registry URL literal
 *   lives in this provider.
 * - `getAllVersions` merges Mountain's version rows by version string, keeping
 *   every target platform for a version; `getAllCompatibleVersions` asks
 *   Mountain for engine-compatible rows (`compatible: true` with the product
 *   version) and then keeps only versions whose target platform is compatible
 *   and whose `engines.vscode` accepts the product version/date. Each mapped
 *   gallery extension's `allTargetPlatforms` carries every target platform its
 *   `versions` rows name, not only the primary version's platform.
 * - `getCompatibleExtension` returns the extension when compatible; otherwise,
 *   when the allowed-extensions service allows it, it queries the gallery with
 *   `compatible`, `queryAllVersions` and the product version for another
 *   compatible version and returns the first row or `null`.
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
 *   requested. `queryAllVersions` is realised by querying each identifier
 *   separately; `source` is forwarded and Mountain logs it as the request
 *   source, while `includeBlockedVersions` is forwarded but Mountain does not
 *   read it (Open VSX publishes no blocked-version metadata).
 * - `query` forwards text, page size, offset, `sortBy`/`sortOrder`/`category`/
 *   `targetPlatform` and the `productVersion`/`compatible`/`preRelease`
 *   options; Mountain's `extensions:search` applies `exclude` client-side
 *   (identifiers removed from the returned page), logs `source`, and parses
 *   `tag:`/`featured` terms out of the text: a `tag:<value>` term filters the
 *   page by the extension's detail tags (one detail read per surviving entry),
 *   and a `featured` term is refused because Open VSX has no featured set (this
 *   provider surfaces that refusal as its empty-page fallback). `sortBy`
 *   aliases are normalised to VS Code `SortBy` spellings (`InstallCount`,
 *   `AverageRating`, `WeightedRating`, `PublisherName`, `Title`,
 *   `LastUpdatedDate`, `PublishedDate`, `NoneOrRelevance`) and `sortOrder` to
 *   `Ascending`/`Descending`; a `category:<value>` term is extracted from the
 *   text and also sent as `category`. Client-side `exclude`/tag filtering keeps
 *   the registry's `total`, so a filtered page can hold fewer rows than
 *   requested.
 * - Signature and translation assets exist only when the registry row names
 *   them; `isSigned` reflects the registry's published signature asset rather
 *   than a local verification. Mountain's gallery download now fetches and
 *   verifies a registry-published `.signature.zip` against the downloaded VSIX
 *   (`Gallery::API::Download::Download_With_Options`) before caching it, unless
 *   the caller's options carry `donotVerifySignature: true` or
 *   `verifySignature: false`; a failed archive fetch/check fails the download
 *   and removes the staged VSIX, and a package with no published archive is
 *   accepted (logged). This provider's `download` forwards `[id, version,
 *   targetPlatform]` and, when no version is pinned, its options object
 *   (`compatible`, `preRelease`, `productVersion`), so verification stays on.
 *   `reportStatistic` is a best-effort no-op; Mountain's
 *   `extensionGallery:reportStatistic` route is a matching no-op and
 *   `extensionGallery:getStatistics` refuses explicitly because Open VSX has
 *   no statistics endpoint.
 * - `getCoreTranslation` and `downloadSignatureArchive` accept an optional
 *   third `CancellationToken` argument and abort the fetch when it fires or
 *   after 30 s; the pre-existing two-argument callers keep working with no
 *   cancellation. A caller that passes no token still gets the timeout.
 * - `getManifest` caches a successful manifest per `id@version#targetPlatform`
 *   for the service's lifetime; a `null` result (transient failure) is not
 *   cached, so the next attempt retries (and drops the cached download URI so
 *   a cleaned cache is re-downloaded). A cleaned download cache is re-fetched
 *   by `download` too.
 * - Local VSIX signature verification and trust anchors are Mountain's
 *   `extensions:install` policy (`LAND_EXTENSION_TRUST_ANCHOR_SHA256` or
 *   product.json `extensionsGallery.trustedSignerSHA256` pins); the gallery
 *   download verification is integrity-only (CMS signature + manifest digests,
 *   no certificate chain/revocation/timestamp), and this provider only reports
 *   the registry-published `isSigned`/signature asset.
 * - In a process without the Land host invoke (browser unit tests and the Node
 *   CLI/server consumers of `ExtensionGalleryServiceWithNoStorageService`),
 *   the whole service is the upstream network-backed implementation: `isEnabled`
 *   uses the manifest check and every network method uses `IRequestService`.
 */

/*! LAND_SUBSTITUTE_GALLERY */
import { DecodeBoundaryJSON } from "@codeeditorland/common/Target/Function/Boundary.js";

import { VSBuffer } from "../../../base/common/buffer.js";

import { URI } from "../../../base/common/uri.js";

import { IConfigurationService } from "../../configuration/common/configuration.js";

import { IEnvironmentService } from "../../environment/common/environment.js";

import { TargetPlatform } from "../../extensions/common/extensions.js";

import { isEngineValid } from "../../extensions/common/extensionValidator.js";

import { IFileService } from "../../files/common/files.js";

import { ILogService } from "../../log/common/log.js";

import { IProductService } from "../../product/common/productService.js";

import { IRequestService } from "../../request/common/request.js";

import { IStorageService } from "../../storage/common/storage.js";

import { ITelemetryService } from "../../telemetry/common/telemetry.js";

import {
	filterLatestExtensionVersionsForTargetPlatform,
	getBlockingInfo,
	getGalleryLinkTemplate,
	AbstractExtensionGalleryService as NativeExtensionGalleryService,
	sortExtensionVersions,
} from "./CELNativeExtensionGalleryService.js";

import { IExtensionGalleryManifestService } from "./extensionGalleryManifest.js";

import {
	IAllowedExtensionsService,
	isTargetPlatformCompatible,
	toTargetPlatform,
} from "./extensionManagement.js";

/** Upper bound for a signature-archive or translation-asset fetch. */
const AssetFetchTimeoutMs = 30_000;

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

/** The host invoke function installed by the route's bridge, or `undefined` before install. */
const FindInvoke = () => {
	const Land = globalThis;

	const Host = Land.__LAND_HOST__;

	if (Host && typeof Host.Invoke === "function") {
		return Host.Invoke;
	}

	return typeof Land.__LAND_HOST_INVOKE__ === "function"
		? Land.__LAND_HOST_INVOKE__
		: undefined;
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

/**
 * Whether the Mountain host invoke is installed. Land's runtime installs it
 * and the gallery is served by Mountain; browser unit tests and the Node CLI
 * have no host, so the upstream network implementation must run unchanged.
 */
const HasHostInvoke = () => typeof FindInvoke() === "function";

/** The extension's `publisher.name` identifier, from either shape. */
const IdentifierOf = (Value) => {
	if (!Value) return undefined;

	if (typeof Value === "string") return Value;

	if (typeof Value.id === "string") return Value.id;

	if (typeof Value.identifier?.id === "string") return Value.identifier.id;

	return undefined;
};

/** The gallery item link: the product's item page, else the build-generated gallery's, else the editor's extension URI. */
const DetailsLink = (ProductService, Identifier, Publisher, Name) => {
	const Configured =
		ProductService?.extensionsGallery?.itemUrl ??
		(globalThis as any).__LAND_EXTENSIONS_GALLERY__?.itemUrl;

	if (typeof Configured !== "string" || Configured.length === 0) {
		// No gallery template is known (isolated substitute without the boot
		// generated gallery): open the editor's own extension details page
		// instead of inventing a registry URL here.
		return `vscode:extension/${encodeURIComponent(Identifier ?? "")}`;
	}

	if (Configured.includes("{")) {
		return Configured.replace("{publisher}", Publisher).replace(
			"{name}",

			Name,
		);
	}

	return `${Configured}?itemName=${encodeURIComponent(Identifier)}`;
};

/** The canonical VS Code `SortBy` spelling for one requested sort, or "". */
const NormalizeSortBy = (SortBy) => {
	if (typeof SortBy !== "string") return "";

	switch (
		SortBy.trim()
			.toLowerCase()
			.replace(/[\s_-]/g, "")
	) {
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

/** The `{ version, date }` product identity the engine checks use, or `undefined`. */
const ProductVersionOption = (ProductService) => {
	const Version = ProductService?.version;

	if (typeof Version !== "string" || Version.length === 0) {
		return undefined;
	}

	const Date = ProductService?.date;

	return typeof Date === "string" && Date.length > 0
		? { date: Date, version: Version }
		: { version: Version };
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

	const Version = typeof Latest.version === "string" ? Latest.version : "";

	const IsPreRelease =
		VersionIsPreRelease(Version) ||
		Latest.isPreReleaseVersion === true ||
		Raw.preRelease === true ||
		Raw.properties?.isPreReleaseVersion === true;

	const HasPreReleaseVersion =
		Raw.hasPreReleaseVersion === true ||
		Versions.some(
			(Each) =>
				Each?.isPreReleaseVersion === true ||
				VersionIsPreRelease(Each?.version),
		);

	const HasReleaseVersion =
		typeof Raw.hasReleaseVersion === "boolean"
			? Raw.hasReleaseVersion
			: Versions.length === 0 ||
				Versions.some(
					(Each) =>
						Each?.isPreReleaseVersion !== true &&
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

	const SignatureFile = Files.find(
		(Each) =>
			Each?.assetType ===
				"Microsoft.VisualStudio.Services.VsixSignature" &&
			typeof Each?.source === "string" &&
			Each.source.length > 0,
	);

	const Signature =
		typeof SignatureFile?.source === "string"
			? SignatureFile.source
			: typeof Raw.signature === "string"
				? Raw.signature
				: "";

	const TranslationPrefix = "Microsoft.VisualStudio.Code.Translation.";

	const CoreTranslations = Files.filter(
		(Each) =>
			typeof Each?.assetType === "string" &&
			Each.assetType.startsWith(TranslationPrefix) &&
			typeof Each?.source === "string" &&
			Each.source.length > 0,
	).map((Each) => [
		Each.assetType.slice(TranslationPrefix.length).toUpperCase(),

		{ fallbackUri: Each.source, uri: Each.source },
	]);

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

	const AllTargetPlatforms = [];

	for (const Each of Versions) {
		const Candidate = toTargetPlatform(
			typeof Each?.targetPlatform === "string" &&
				Each.targetPlatform.length > 0
				? Each.targetPlatform
				: TargetPlatform.UNIVERSAL,
		);

		if (!AllTargetPlatforms.includes(Candidate)) {
			AllTargetPlatforms.push(Candidate);
		}
	}

	if (AllTargetPlatforms.length === 0) {
		AllTargetPlatforms.push(Platform);
	}

	const Published =
		typeof Raw.publishedDate === "number"
			? Raw.publishedDate
			: Date.parse(Raw.publishedDate || "") || 0;

	const Updated =
		typeof Raw.lastUpdated === "number"
			? Raw.lastUpdated
			: Date.parse(Raw.lastUpdated || "") || 0;

	return {
		allTargetPlatforms: AllTargetPlatforms,

		assets: {
			changelog: { fallbackUri: "", uri: "" },

			coreTranslations: CoreTranslations,

			download: { fallbackUri: Download, uri: Download },

			icon: Icon ? { fallbackUri: Icon, uri: Icon } : null,

			license: null,

			// The workbench gates its `getManifest`/`getReadme`/`getChangelog`
			// calls on these assets being present; the provider overrides
			// those methods, so the placeholders only open the gate.
			manifest: { fallbackUri: "", uri: "" },

			readme: { fallbackUri: "", uri: "" },

			repository: null,

			signature: Signature
				? { fallbackUri: Signature, uri: Signature }
				: null,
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

		isSigned: Raw.isSigned === true || Signature.length > 0,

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
			Raw.publisher?.displayName || Raw.publisherDisplayName || Publisher,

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

		this.landAllowedExtensionsService = allowedExtensionsService;

		this.landProductService = productService;

		this.landTelemetryService = telemetryService;

		this.landDownloads = new Map();

		this.landManifests = new Map();
	}

	isEnabled() {
		try {
			// Mountain serves the gallery routes (`extensions:search`,
			// `extensions:query`, ...) whenever the Land host invoke is
			// installed, independent of whether `product.json` carries an
			// `extensionsGallery` object. The upstream manifest check would
			// report false on a product without one and leave the Extensions
			// view with an empty marketplace.
			if (typeof FindInvoke() === "function") {
				return true;
			}
		} catch {
			// Fall through to the upstream manifest check.
		}

		return super.isEnabled();
	}

	async query(options, token) {
		if (!HasHostInvoke()) {
			return await super.query(options, token);
		}

		const Text = typeof options?.text === "string" ? options.text : "";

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
			ProductVersionOption(this.landProductService);

		const IncludePreRelease = options?.includePreRelease === true;

		const Search = async (Offset) => {
			try {
				const Result = await MountainInvoke("extensions:search", [
					{
						category: Category,

						compatible: options?.compatible === true,

						exclude: Array.isArray(options?.exclude)
							? options.exclude
							: undefined,

						offset: Offset,

						pageSize: PageSize,

						preRelease: IncludePreRelease,

						productVersion: ProductVersion,

						sortBy: SortBy,

						sortOrder: SortOrder,

						source:
							typeof options?.source === "string"
								? options.source
								: undefined,

						targetPlatform: TargetPlatform,

						text: Text,
					},
				]);

				return {
					Items: (Array.isArray(Result?.galleryExtensions)
						? Result.galleryExtensions
						: []
					)
						.map((Each) =>
							ToGalleryExtension(Each, this.landProductService),
						)
						.filter(Boolean),

					Total: Number(Result?.total) || 0,
				};
			} catch (Error) {
				console.error(
					"[Land] extensionGallery.query failed:",

					Error,
				);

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
		if (!HasHostInvoke()) {
			return await super.getExtensions(extensionInfos, arg1, arg2);
		}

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
			Infos.length === 1 && typeof Infos[0]?.version === "string"
				? Infos[0].version
				: "";

		const QueryOptions = {
			compatible: Options.compatible === true,

			includeBlockedVersions: Options.includeBlockedVersions === true,

			preRelease: Infos.some((Each) => Each?.preRelease === true),

			productVersion:
				Options.productVersion ??
				ProductVersionOption(this.landProductService),

			queryAllVersions: Options.queryAllVersions === true,

			source:
				typeof Options.source === "string" ? Options.source : undefined,

			targetPlatform: TargetPlatform,

			version: RequestedVersion,
		};

		// Mountain's single-identifier form returns the full version history;
		// its multi-identifier form returns only the primary version per row.
		// Asking for all versions therefore queries each identifier separately.
		const Groups =
			Options.queryAllVersions === true && IDs.length > 1
				? IDs.map((Each) => [Each])
				: [IDs];

		try {
			const Rows = [];

			for (const Group of Groups) {
				const Result = await MountainInvoke("extensions:query", [
					Group,

					QueryOptions,
				]);

				if (Array.isArray(Result)) Rows.push(...Result);
			}

			return Rows.map((Each) =>
				ToGalleryExtension(Each, this.landProductService),
			).filter(Boolean);
		} catch (Error) {
			console.error(
				`[Land] extensionGallery.getExtensions failed for ${IDs.join(", ")}:`,

				Error,
			);

			return [];
		}
	}

	async isExtensionCompatible(
		extension,

		includePreRelease,

		targetPlatform,

		productVersion,
	) {
		if (!HasHostInvoke()) {
			return await super.isExtensionCompatible(
				extension,

				includePreRelease,

				targetPlatform,

				productVersion,
			);
		}

		const Platforms = Array.isArray(extension?.allTargetPlatforms)
			? extension.allTargetPlatforms
			: [TargetPlatform.UNIVERSAL];

		if (
			!isTargetPlatformCompatible(
				extension?.properties?.targetPlatform ??
					TargetPlatform.UNIVERSAL,

				Platforms,

				targetPlatform,
			)
		) {
			return false;
		}

		const Engine =
			extension?.properties?.engine ?? extension?.engine ?? undefined;

		const ResolvedProductVersion =
			productVersion ?? ProductVersionOption(this.landProductService);

		const ProductVersion =
			typeof ResolvedProductVersion === "string"
				? ResolvedProductVersion
				: ResolvedProductVersion?.version;

		if (
			typeof Engine === "string" &&
			Engine.length > 0 &&
			typeof ProductVersion === "string" &&
			ProductVersion.length > 0
		) {
			return isEngineValid(
				Engine,

				ProductVersion,

				ResolvedProductVersion?.date,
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
		if (!HasHostInvoke()) {
			return await super.getCompatibleExtension(
				extension,

				includePreRelease,

				targetPlatform,

				productVersion,
			);
		}

		if (
			await this.isExtensionCompatible(
				extension,

				includePreRelease,

				targetPlatform,

				productVersion,
			)
		)
			return extension;

		const Allowed = this.landAllowedExtensionsService;

		if (
			Allowed &&
			typeof Allowed.isAllowed === "function" &&
			Allowed.isAllowed({
				id: extension?.identifier?.id,

				publisherDisplayName: extension?.publisherDisplayName,
			}) !== true
		) {
			return null;
		}

		// The current version is incompatible: ask the gallery for another
		// compatible version, exactly like the upstream fallback.
		const Result = await this.getExtensions(
			[
				{
					...extension?.identifier,

					hasPreRelease: extension?.hasPreReleaseVersion,

					preRelease: includePreRelease,
				},
			],

			{
				compatible: true,

				productVersion:
					productVersion ??
					ProductVersionOption(this.landProductService),

				queryAllVersions: true,

				targetPlatform,
			},
		);

		return Result[0] ?? null;
	}

	/** Mountain's version rows merged by version string, with engine kept for filtering. */
	async LandVersionEntries(
		ID,

		IncludePreRelease,

		TargetPlatform,

		Compatible,
	) {
		try {
			const Result = await MountainInvoke("extensions:query", [
				[ID],

				{
					compatible: Compatible === true,

					// `undefined` leaves Mountain's default (include pre-release);
					// an explicit boolean filters as asked.
					preRelease:
						IncludePreRelease === undefined
							? undefined
							: !!IncludePreRelease,

					productVersion: ProductVersionOption(
						this.landProductService,
					),

					targetPlatform:
						typeof TargetPlatform === "string"
							? TargetPlatform
							: "",
				},
			]);

			const Entries = Array.isArray(Result) ? Result : [];

			const Merged = new Map();

			for (const Entry of Entries) {
				const EntryEngine =
					typeof Entry?.engine === "string" && Entry.engine.length > 0
						? Entry.engine
						: typeof Entry?.engines?.vscode === "string"
							? Entry.engines.vscode
							: undefined;

				const Updated =
					typeof Entry?.lastUpdated === "number"
						? Entry.lastUpdated
						: Date.parse(Entry?.lastUpdated || "") || 0;

				for (const Each of Entry?.versions ?? []) {
					const Version =
						typeof Each?.version === "string" ? Each.version : "";

					if (!Version) continue;

					const Engine =
						typeof Each?.engine === "string" &&
						Each.engine.length > 0
							? Each.engine
							: EntryEngine;

					const Platform = toTargetPlatform(
						Each?.targetPlatform || TargetPlatform.UNIVERSAL,
					);

					const Existing = Merged.get(Version);

					if (Existing) {
						if (!Existing.targetPlatforms.includes(Platform)) {
							Existing.targetPlatforms.push(Platform);
						}

						if (!Existing.engine && Engine) {
							Existing.engine = Engine;
						}

						continue;
					}

					Merged.set(Version, {
						date: new Date(Updated).toISOString(),

						engine: Engine,

						isPreReleaseVersion:
							Each?.isPreReleaseVersion === true ||
							VersionIsPreRelease(Version),

						targetPlatforms: [Platform],

						version: Version,
					});
				}
			}

			return Array.from(Merged.values());
		} catch (Error) {
			console.error(
				`[Land] extensionGallery.LandVersionEntries failed for ${ID}:`,

				Error,
			);

			return [];
		}
	}

	async getAllVersions(
		extensionIdentifier,

		includePreRelease,

		targetPlatform,
	) {
		if (!HasHostInvoke()) {
			return await super.getAllVersions(extensionIdentifier);
		}

		const ID = IdentifierOf(extensionIdentifier);

		if (!ID) return [];

		return (
			await this.LandVersionEntries(
				ID,

				includePreRelease,

				targetPlatform,

				false,
			)
		).map(({ engine: _Engine, ...Rest }) => Rest);
	}

	async getAllCompatibleVersions(
		extensionIdentifier,

		includePreRelease,

		targetPlatform,
	) {
		if (!HasHostInvoke()) {
			return await super.getAllCompatibleVersions(
				extensionIdentifier,

				includePreRelease,

				targetPlatform,
			);
		}

		const ID = IdentifierOf(extensionIdentifier);

		if (!ID) return [];

		const Entries = await this.LandVersionEntries(
			ID,

			includePreRelease,

			targetPlatform,

			true,
		);

		const ProductVersion = ProductVersionOption(this.landProductService);

		return Entries.filter((Each) => {
			if (
				!Each.targetPlatforms.some((Platform) =>
					isTargetPlatformCompatible(
						Platform,

						Each.targetPlatforms,

						targetPlatform,
					),
				)
			)
				return false;

			// Mountain already filtered `engines.vscode` when `compatible` is
			// set; re-check locally so a host that ignores the option still
			// answers with compatible versions only.
			if (
				typeof Each.engine === "string" &&
				Each.engine.length > 0 &&
				typeof ProductVersion?.version === "string" &&
				ProductVersion.version.length > 0
			) {
				return isEngineValid(
					Each.engine,

					ProductVersion.version,

					ProductVersion.date,
				);
			}

			return true;
		}).map(({ engine: _Engine, ...Rest }) => Rest);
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
		if (!HasHostInvoke()) {
			return await super.download(extension, location, operation);
		}

		const ID = IdentifierOf(extension);

		if (!ID) {
			throw new Error(
				"extensionGallery: download requires an identifier",
			);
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

		try {
			await this.landFileService.copy(
				URI.revive(
					await this.EnsureDownloaded(
						ID,

						Version,

						TargetPlatform,

						Options,
					),
				),

				location,

				true,
			);
		} catch (First) {
			// The cache may have been cleaned since the download; fetch once more.
			this.landDownloads.delete(DownloadKey(ID, Version, TargetPlatform));

			await this.landFileService.copy(
				URI.revive(
					await this.EnsureDownloaded(
						ID,

						Version,

						TargetPlatform,

						Options,
					),
				),

				location,

				true,
			);
		}
	}

	async downloadSignatureArchive(extension, location, token) {
		if (!HasHostInvoke()) {
			return await super.downloadSignatureArchive(extension, location);
		}

		const Signature = extension?.assets?.signature;

		const URL =
			typeof Signature?.uri === "string" && Signature.uri.length > 0
				? Signature.uri
				: typeof Signature?.fallbackUri === "string"
					? Signature.fallbackUri
					: "";

		if (!URL) {
			// Match upstream: a gallery extension without a signature asset has
			// no archive to download.
			throw new Error("No signature asset found");
		}

		if (!this.landFileService) {
			throw new Error(
				"extensionGallery: file service unavailable for signature archive",
			);
		}

		if (typeof fetch !== "function") {
			throw new Error(
				"extensionGallery: fetch unavailable for signature archive",
			);
		}

		if (token?.isCancellationRequested === true) {
			throw new Error(
				"extensionGallery: signature archive download cancelled",
			);
		}

		const Controller =
			typeof AbortController === "function"
				? new AbortController()
				: undefined;

		let Subscription;

		let Timer;

		if (Controller) {
			if (typeof token?.onCancellationRequested === "function") {
				Subscription = token.onCancellationRequested(() => {
					try {
						Controller.abort();
					} catch {
						/* swallow */
					}
				});
			}

			Timer = setTimeout(() => {
				try {
					Controller.abort();
				} catch {
					/* swallow */
				}
			}, AssetFetchTimeoutMs);
		}

		try {
			const Response = await fetch(
				URL,

				Controller ? { signal: Controller.signal } : undefined,
			);

			if (!Response.ok) {
				throw new Error(
					`extensionGallery: signature archive download failed (${Response.status})`,
				);
			}

			await this.landFileService.writeFile(
				location,

				VSBuffer.wrap(new Uint8Array(await Response.arrayBuffer())),
			);
		} finally {
			clearTimeout(Timer);

			try {
				Subscription?.dispose?.();
			} catch {
				/* swallow */
			}
		}
	}

	async reportStatistic(publisher, name, version, type) {
		if (!HasHostInvoke()) {
			return await super.reportStatistic(publisher, name, version, type);
		}

		// Mountain exposes no statistics handler; the workbench treats this as
		// best-effort telemetry.
	}

	async getReadme(extension, token) {
		if (!HasHostInvoke()) {
			return await super.getReadme(extension, token);
		}

		return await this.FetchText(
			extension,

			"README.md",

			token,

			"extensionGallery:getReadme",
		);
	}

	async getManifest(extension, token) {
		if (!HasHostInvoke()) {
			return await super.getManifest(extension, token);
		}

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
			const Answer =
				(await MountainInvoke(
					"extensions:getManifest",

					[
						await this.EnsureDownloaded(
							ID,

							Version,

							TargetPlatform,
						),
					],
				)) ?? null;

			// Cache only a real manifest: a transient download/read failure
			// must be retryable on the next install attempt instead of
			// pinning `null` for the service lifetime.
			if (Answer) {
				this.landManifests.set(Key, Answer);
			}

			return Answer;
		} catch (Error) {
			// Drop the cached cache-file URI so the next attempt re-runs the
			// Mountain download instead of retrying a cleaned/missing path.
			this.landDownloads.delete(Key);

			// Do not hide the host's download/manifest failure: the install
			// prompt reads this log when the manifest is reported missing.
			console.error(
				`[Land] extensionGallery.getManifest failed for ${Key}:`,

				Error,
			);

			return null;
		}
	}

	async getChangelog(extension, token) {
		if (!HasHostInvoke()) {
			return await super.getChangelog(extension, token);
		}

		return await this.FetchText(
			extension,

			"CHANGELOG.md",

			token,

			"extensionGallery:getChangelog",
		);
	}

	async getCoreTranslation(extension, languageId, token) {
		if (!HasHostInvoke()) {
			return await super.getCoreTranslation(extension, languageId);
		}

		const Locale = String(languageId ?? "").toUpperCase();

		if (!Locale) return null;

		const Asset = (
			Array.isArray(extension?.assets?.coreTranslations)
				? extension.assets.coreTranslations
				: []
		).find(
			(Each) =>
				Array.isArray(Each) && String(Each[0]).toUpperCase() === Locale,
		)?.[1];

		const URL =
			typeof Asset?.uri === "string" && Asset.uri.length > 0
				? Asset.uri
				: typeof Asset?.fallbackUri === "string"
					? Asset.fallbackUri
					: "";

		if (!URL || typeof fetch !== "function") return null;

		if (token?.isCancellationRequested === true) return null;

		const Controller =
			typeof AbortController === "function"
				? new AbortController()
				: undefined;

		let Subscription;

		let Timer;

		if (Controller) {
			if (typeof token?.onCancellationRequested === "function") {
				Subscription = token.onCancellationRequested(() => {
					try {
						Controller.abort();
					} catch {
						/* swallow */
					}
				});
			}

			Timer = setTimeout(() => {
				try {
					Controller.abort();
				} catch {
					/* swallow */
				}
			}, AssetFetchTimeoutMs);
		}

		try {
			const Response = await fetch(
				URL,

				Controller ? { signal: Controller.signal } : undefined,
			);

			if (!Response.ok) return null;

			const Text = await Response.text();

			if (!Text) return null;

			const Decoded = DecodeBoundaryJSON(Text);

			return Decoded.Accept ? Decoded.Value : null;
		} catch {
			return null;
		} finally {
			clearTimeout(Timer);

			try {
				Subscription?.dispose?.();
			} catch {
				/* swallow */
			}
		}
	}

	async getExtensionsControlManifest() {
		if (!HasHostInvoke()) {
			return await super.getExtensionsControlManifest();
		}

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

	async FetchText(extension, Path, Token, Method) {
		const ID = IdentifierOf(extension);

		const Version =
			typeof extension?.version === "string" ? extension.version : "";

		// Mountain reads README.md/CHANGELOG.md through the registry's Open VSX
		// file endpoint when the product names no resource template.
		const ViaMountain = async () => {
			if (!ID || typeof Method !== "string" || Method.length === 0) {
				return "";
			}

			if (Token?.isCancellationRequested === true) return "";

			try {
				const Text = await MountainInvoke(Method, [ID, Version]);

				return typeof Text === "string" ? Text : "";
			} catch {
				return "";
			}
		};

		let Subscription;

		try {
			if (typeof fetch !== "function") return await ViaMountain();

			if (Token?.isCancellationRequested === true) return "";

			const Template =
				this.landProductService?.extensionsGallery?.resourceUrlTemplate;

			if (typeof Template !== "string" || Template.length === 0) {
				return await ViaMountain();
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

			const Controller =
				typeof AbortController === "function"
					? new AbortController()
					: undefined;

			if (
				Controller &&
				typeof Token?.onCancellationRequested === "function"
			) {
				Subscription = Token.onCancellationRequested(() => {
					try {
						Controller.abort();
					} catch {
						/* swallow */
					}
				});
			}

			const Response = await fetch(
				URL,

				Controller ? { signal: Controller.signal } : undefined,
			);

			if (!Response.ok) return await ViaMountain();

			return await Response.text();
		} catch {
			return await ViaMountain();
		} finally {
			try {
				Subscription?.dispose?.();
			} catch {
				/* swallow */
			}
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
