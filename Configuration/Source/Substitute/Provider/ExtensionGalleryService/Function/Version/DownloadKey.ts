// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Version/DownloadKey.ts: the download-cache key for one identifier, version and target platform.
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Version/DownloadKey
 */

/** The download-cache key for one identifier, version and target platform. */
export default (Identifier, Version, TargetPlatform) =>
	`${Identifier}@${Version || "latest"}#${TargetPlatform || "host"}`;
