// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Worker/ClassicImport.ts: one classic-worker script line.
 *
 * @module Worker/ClassicImport
 *
 * ## Contract
 *
 * - Produces `importScripts('__LAND_ENTRY__');` with `__LAND_ENTRY__` replaced by the script or entry specifier (mechanism: `Programs.rs` `Script_Lines`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the free `__LAND_ENTRY__` placeholder, the `importScripts` global, and `// @ts-nocheck`.
 * - Loads one specifier per rendered line and performs no resolution or error handling.
 */

importScripts('__LAND_ENTRY__');
