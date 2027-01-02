// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Gallery/ToGalleryExtension.ts: map one Mountain gallery row onto the workbench's `IGalleryExtension`.
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Gallery/ToGalleryExtension
 */

import { TargetPlatform } from "../../../../../extensions/common/extensions.js";

import { toTargetPlatform } from "../../../extensionManagement.js";

import DetailsLink from "./DetailsLink.js";

import VersionIsPreRelease from "../Version/VersionIsPreRelease.js";

/**
 * Map one Mountain gallery row (the shape `ExtensionManagement::Gallery`
 * returns) onto the workbench's `IGalleryExtension`.
 */
export default (Raw, ProductService) => {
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
