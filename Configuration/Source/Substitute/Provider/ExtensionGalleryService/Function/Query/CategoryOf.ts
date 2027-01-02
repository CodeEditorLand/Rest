// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Query/CategoryOf.ts: the category named by a `category:<value>` term in search text, or "".
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Query/CategoryOf
 */

/** The category named by a `category:<value>` term in search text, or "". */
export default (Text) => {
	if (typeof Text !== "string") return "";

	const Match = Text.match(/\bcategory:("([^"]*)"|([^"]\S*))(\s+|\b|$)/i);

	if (!Match) return "";

	return Match[3] || Match[2] || Match[1] || "";
};
