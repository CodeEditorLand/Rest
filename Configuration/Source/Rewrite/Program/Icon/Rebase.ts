// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Icon/Rebase.ts: rebases persisted file-icon-theme URLs onto the current origin.
 *
 * @module Icon/Rebase
 *
 * ## Contract
 *
 * - Inserted after `const data = JSON.parse(input);` in `fileIconThemeData.js` by `Rewrite::Resource::Icon` with marker `__LAND_FILE_ICON_THEME_STORAGE_REBASE_V1__`.
 * - Rewrites loopback origins (`http://localhost:<port>`, `http://127.0.0.1:<port>`, `http://[::1]:<port>`) in a persisted `styleSheetContent` to `globalThis.location.origin`, so a stylesheet stored by a prior run whose page origin used a different ephemeral port requests fonts from the current origin.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on `data` from the surrounding `fromStorageData` scope, `globalThis.location`, and `// @ts-nocheck`.
 * - Only loopback origins are rebased; external absolute URLs are left untouched.
 */

if (data && typeof data.styleSheetContent === "string") {

	data.styleSheetContent = data.styleSheetContent.replace(
		/https?:\/\/(?:localhost|127\.0\.0\.1|\[::1\]):\d+/g,

		globalThis.location.origin,
	);
}
