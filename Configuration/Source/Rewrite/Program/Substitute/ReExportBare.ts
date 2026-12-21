// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Substitute/ReExportBare.ts: one re-exported name under its original name.
 *
 * @module Substitute/ReExportBare
 *
 * ## Contract
 *
 * - Produces `export { __LAND_ORIGINAL__ } from "__LAND_SPECIFIER__"`; `__LAND_ORIGINAL__` is the export name and `__LAND_SPECIFIER__` the provider module specifier (mechanism: `Programs.rs` `Substitute_Re_Export_Bare`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the two placeholders and on `// @ts-nocheck`.
 * - Re-exports one name only and does not verify that the provider exports it.
 */

export { __LAND_ORIGINAL__ } from "__LAND_SPECIFIER__";
