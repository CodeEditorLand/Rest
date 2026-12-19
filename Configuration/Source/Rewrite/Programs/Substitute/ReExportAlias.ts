// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Substitute/ReExportAlias.ts: one re-exported name under an alias.
 *
 * @module Substitute/ReExportAlias
 *
 * ## Contract
 *
 * - Produces `export { __LAND_REPLACEMENT__ as __LAND_ORIGINAL__ } from "__LAND_SPECIFIER__"`; `__LAND_REPLACEMENT__` is the provider's export name, `__LAND_ORIGINAL__` the name the upstream module exported, and `__LAND_SPECIFIER__` the provider specifier (mechanism: `Programs.rs` `Substitute_Re_Export_Alias`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the three placeholders and on `// @ts-nocheck`.
 * - Re-exports one name only and does not verify that the provider exports it.
 */

export { __LAND_REPLACEMENT__ as __LAND_ORIGINAL__ } from "__LAND_SPECIFIER__";
