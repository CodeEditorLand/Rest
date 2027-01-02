// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Query/NormalizeSortOrder.ts: the `Ascending`/`Descending` spelling of one requested sort order, or "".
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Query/NormalizeSortOrder
 */

/** The `Ascending`/`Descending` spelling of one requested sort order, or "". */
export default (SortOrder) => {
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
