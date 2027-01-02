// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Version/ProductVersionOption.ts: the `{ version, date }` product identity the engine checks use, or `undefined`.
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Version/ProductVersionOption
 */

/** The `{ version, date }` product identity the engine checks use, or `undefined`. */
export default (ProductService) => {
	const Version = ProductService?.version;

	if (typeof Version !== "string" || Version.length === 0) {
		return undefined;
	}

	const Date = ProductService?.date;

	return typeof Date === "string" && Date.length > 0
		? { date: Date, version: Version }
		: { version: Version };
};
