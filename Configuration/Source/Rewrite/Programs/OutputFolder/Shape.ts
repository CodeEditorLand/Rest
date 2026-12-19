// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/OutputFolder/Shape.ts: the promise shape the output-folder creation leaves behind.
 *
 * @module OutputFolder/Shape
 *
 * ## Contract
 *
 * - Produces `__LAND_ANCHOR__.then(() => __LAND_UNDEFINED__)`; `__LAND_ANCHOR__` is replaced with the empty string and `__LAND_UNDEFINED__` with `undefined`, yielding `.then(() => undefined)` (mechanism: `Programs.rs` `OutputFolder_Shape`).
 * - Used as the exact anchor `Insert::Fn` looks for in `workbench/contrib/output/browser/outputServices.js` (mechanism: `Rewrite::OutputFolder::Fn`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the free `__LAND_ANCHOR__` placeholder and on `// @ts-nocheck`.
 * - Matches only the exact emitted `.then(() => undefined)` shape; an upstream change is `Absent`.
 */

__LAND_ANCHOR__.then(() => __LAND_UNDEFINED__)
