// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Gallery/TargetPlatformOf.ts: the target platform named by one gallery extension envelope, or "".
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Gallery/TargetPlatformOf
 */

/** The target platform named by one gallery extension envelope, or "". */
export default (Extension) => {
	const Value =
		Extension?.properties?.targetPlatform ?? Extension?.targetPlatform;

	return typeof Value === "string" ? Value : "";
};
