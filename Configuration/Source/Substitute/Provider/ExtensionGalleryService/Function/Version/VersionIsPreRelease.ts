// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Version/VersionIsPreRelease.ts: whether a version string carries a semver pre-release suffix.
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Version/VersionIsPreRelease
 */

/** Whether a version string carries a semver pre-release suffix. */
export default (Version) => {
	if (typeof Version !== "string" || Version.length === 0) return false;

	return Version.split("+")[0].includes("-");
};
