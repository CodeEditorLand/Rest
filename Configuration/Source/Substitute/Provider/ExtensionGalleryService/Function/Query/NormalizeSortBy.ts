// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Query/NormalizeSortBy.ts: the canonical VS Code `SortBy` spelling for one requested sort, or "".
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Query/NormalizeSortBy
 */

/** The canonical VS Code `SortBy` spelling for one requested sort, or "". */
export default (SortBy) => {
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
