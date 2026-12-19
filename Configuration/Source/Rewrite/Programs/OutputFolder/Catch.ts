// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/OutputFolder/Catch.ts: the rejection handler appended after the output-folder promise shape.
 *
 * @module OutputFolder/Catch
 *
 * ## Contract
 *
 * - Produces `__LAND_ANCHOR__.catch(() => __LAND_UNDEFINED__)`; `__LAND_ANCHOR__` is replaced with the empty string and `__LAND_UNDEFINED__` with `undefined`, yielding `.catch(() => undefined)` (mechanism: `Programs.rs` `OutputFolder_Catch_Handler`).
 * - Appended after the exact promise shape in `workbench/contrib/output/browser/outputServices.js` so the lazy output-folder rejection is swallowed (mechanism: `Rewrite::OutputFolder::Fn` `Insert::Fn`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the free `__LAND_ANCHOR__` placeholder and on `// @ts-nocheck`.
 * - Swallows only the rejection attached to the matched promise; a changed promise shape is `Absent`.
 */

__LAND_ANCHOR__.catch(() => __LAND_UNDEFINED__)
