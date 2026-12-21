// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Substitute/ReExportDefault.ts: the provider's default export.
 *
 * @module Substitute/ReExportDefault
 *
 * ## Contract
 *
 * - Produces `export { default } from "__LAND_SPECIFIER__"` with `__LAND_SPECIFIER__` replaced by the provider module specifier (mechanism: `Programs.rs` `Substitute_Re_Export_Default`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `__LAND_SPECIFIER__` placeholder and on `// @ts-nocheck`.
 * - Re-exports only the provider's default binding.
 */

export { default } from "__LAND_SPECIFIER__";
