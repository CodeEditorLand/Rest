__LAND_ASSET_MARKER__;

// Extension fonts/icons/styles must use the page's HTTP(S) origin:
// WebKit blocks `vscode-file://` as mixed content on HTTPS, while
// Chromium/WebView2 blocks custom-scheme fonts as non-CORS requests.
if (
	(uri.scheme === Schemas.file ||
		uri.scheme === Schemas.vscodeFileResource) &&
	typeof globalThis.location === "object" &&
	globalThis.location &&
	/^https?:$/.test(globalThis.location.protocol)
) {

	const __LandPath = uri.path.replace(/\\/g, "/");

	const __LandExtensionAt = __LandPath.indexOf("__LAND_ASSET_TREE__");

	if (__LandExtensionAt >= 0) {
		return URI.parse(
			globalThis.location.origin +
				"__LAND_ASSET_MOUNT__" +
				__LandPath.slice(
					__LandExtensionAt + "__LAND_ASSET_TREE__".length,
				),
		);
	}

	const __LandStaticAt = __LandPath.indexOf("__LAND_ASSET_MOUNT__");

	if (__LandStaticAt >= 0) {
		return URI.parse(
			globalThis.location.origin + __LandPath.slice(__LandStaticAt),
		);
	}

	if (globalThis.location.protocol === "https:") {
		const __LandUserAt = __LandPath.indexOf("__LAND_ASSET_USER__");

		if (__LandUserAt >= 0) {
			return URI.parse(
				globalThis.location.origin +
					"__LAND_ASSET_USER_MOUNT__" +
					__LandPath.slice(
						__LandUserAt + "__LAND_ASSET_USER__".length,
					),
			);
		}
	}
}
