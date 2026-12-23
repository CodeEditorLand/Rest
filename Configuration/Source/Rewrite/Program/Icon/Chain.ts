// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Icon/Chain.ts: rewrites the scheme URLs an icon stylesheet bakes into its CSS.
 *
 * @module Icon/Chain
 *
 * ## Contract
 *
 * - Inserted after the join expression in `iconsStyleSheet.js` and `fileIconThemeData.js` (mechanism: `Rewrite::Icon::Fn` `Insert::Fn` with the join expression as anchor).
 * - Replaces `__LAND_SCHEME____LAND_APP_ESCAPED__out\/` with `location.origin + <Application>`, then `__LAND_SCHEME__` and `__LAND_FILE_SCHEME__` with `location.origin + <Extension>`.
 * - `__LAND_ANCHOR__` is replaced with the empty string; the placement fills `__LAND_SCHEME__` and `__LAND_FILE_SCHEME__` slash-escaped, `__LAND_APP_ESCAPED__` with the application path stripped of its leading `/` and slash-escaped, and `__LAND_APPLICATION__`/`__LAND_EXTENSION__` raw (mechanism: `Program.rs` `Icon_Chain_For`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `globalThis.location` global and on `// @ts-nocheck`.
 * - Only rewrites the three fixed URL shapes; any other scheme URL in the CSS is left untouched.
 */

__LAND_ANCHOR__
	.replace(
		/__LAND_SCHEME____LAND_APP_ESCAPED__out\//g,

		globalThis.location.origin + "__LAND_APPLICATION__",
	)
	.replace(
		/__LAND_SCHEME__/g,

		globalThis.location.origin + "__LAND_EXTENSION__",
	)
	.replace(
		/__LAND_FILE_SCHEME__/g,

		globalThis.location.origin + "__LAND_EXTENSION__",
	);
