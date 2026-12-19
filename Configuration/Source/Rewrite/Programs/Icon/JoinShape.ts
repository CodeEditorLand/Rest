// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Icon/JoinShape.ts: the expression that joins the CSS rules in the icon modules.
 *
 * @module Icon/JoinShape
 *
 * ## Contract
 *
 * - Produces `__LAND_ANCHOR__.join("\n")` for `Insert::Fn` to anchor on in `iconsStyleSheet.js` and `fileIconThemeData.js` (mechanism: `Rewrite::Icon::Fn`).
 * - `__LAND_ANCHOR__` is replaced with the collection name: `rules` in `iconsStyleSheet.js`, `cssRules` in `fileIconThemeData.js` (mechanism: `Programs.rs` `Icon_Join_Shape`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the free `__LAND_ANCHOR__` placeholder and on `// @ts-nocheck`.
 * - Matches only a `.join("\n")` on the named collection; a different separator or receiver is `Absent`.
 */

__LAND_ANCHOR__.join("\n")
