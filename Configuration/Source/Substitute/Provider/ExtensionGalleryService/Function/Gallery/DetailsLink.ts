// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Gallery/DetailsLink.ts: the gallery item link: the product's item page, else the build-generated gallery's, else the editor's extension URI.
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Gallery/DetailsLink
 */

/** The gallery item link: the product's item page, else the build-generated gallery's, else the editor's extension URI. */
export default (ProductService, Identifier, Publisher, Name) => {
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
