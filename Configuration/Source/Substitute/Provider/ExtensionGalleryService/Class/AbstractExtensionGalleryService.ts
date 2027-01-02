// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Class/AbstractExtensionGalleryService.ts: Mountain-backed extension gallery base class and its decorator wiring.
 *
 * @module Substitute/Provider/ExtensionGalleryService/Class/AbstractExtensionGalleryService
 */

import { DecodeBoundaryJSON } from "@codeeditorland/common/Target/Function/Boundary.js";

import { VSBuffer } from "../../../../../base/common/buffer.js";

import { URI } from "../../../../../base/common/uri.js";

import { IConfigurationService } from "../../../../configuration/common/configuration.js";

import { IEnvironmentService } from "../../../../environment/common/environment.js";

import { TargetPlatform } from "../../../../extensions/common/extensions.js";

import { isEngineValid } from "../../../../extensions/common/extensionValidator.js";

import { IFileService } from "../../../../files/common/files.js";

import { ILogService } from "../../../../log/common/log.js";

import { IProductService } from "../../../../product/common/productService.js";

import { IRequestService } from "../../../../request/common/request.js";

import { ITelemetryService } from "../../../../telemetry/common/telemetry.js";

import { AbstractExtensionGalleryService as NativeExtensionGalleryService } from "../../CELNativeExtensionGalleryService.js";

import { IExtensionGalleryManifestService } from "../../extensionGalleryManifest.js";

import { IAllowedExtensionsService, isTargetPlatformCompatible, toTargetPlatform } from "../../extensionManagement.js";

import Decorate from "../Function/Decorator/Decorate.js";

import DecorateParameter from "../Function/Decorator/DecorateParameter.js";

import FindInvoke from "../Function/Host/FindInvoke.js";

import HasHostInvoke from "../Function/Host/HasHostInvoke.js";

import MountainInvoke from "../Function/Host/MountainInvoke.js";

import IdentifierOf from "../Function/Gallery/IdentifierOf.js";

import TargetPlatformOf from "../Function/Gallery/TargetPlatformOf.js";

import ToGalleryExtension from "../Function/Gallery/ToGalleryExtension.js";

import CategoryOf from "../Function/Query/CategoryOf.js";

import NormalizeSortBy from "../Function/Query/NormalizeSortBy.js";

import NormalizeSortOrder from "../Function/Query/NormalizeSortOrder.js";

import DownloadKey from "../Function/Version/DownloadKey.js";

import ProductVersionOption from "../Function/Version/ProductVersionOption.js";

import VersionIsPreRelease from "../Function/Version/VersionIsPreRelease.js";

import AssetFetchTimeoutMs from "../Value/AssetFetchTimeoutMs.js";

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

export default AbstractExtensionGalleryService;
