// @ts-nocheck
/**
 * Chain - rewrite the scheme URLs an icon stylesheet bakes into its CSS.
 *
 * Appended to the join expression in `iconsStyleSheet.js` and
 * `fileIconThemeData.js` (the `__LAND_ANCHOR__` placeholder). The placement
 * values fill the other placeholders: `__LAND_SCHEME__`,
 * `__LAND_APP_ESCAPED__`, `__LAND_APPLICATION__`, `__LAND_EXTENSION__`,
 * `__LAND_FILE_SCHEME__`.
 */

__LAND_ANCHOR__
	.replace(/__LAND_SCHEME____LAND_APP_ESCAPED__out\//g, (globalThis).location.origin + '__LAND_APPLICATION__')
	.replace(/__LAND_SCHEME__/g, (globalThis).location.origin + '__LAND_EXTENSION__')
	.replace(/__LAND_FILE_SCHEME__/g, (globalThis).location.origin + '__LAND_EXTENSION__');
