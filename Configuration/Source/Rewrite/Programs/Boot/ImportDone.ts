// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Boot/ImportDone.ts: performance mark after the workbench module import.
 *
 * @module Boot/ImportDone
 *
 * ## Contract
 *
 * - Inserted after `const result = await import(workbenchUrl);` in `vs/code/electron-browser/workbench/workbench.js` (mechanism: `Programs.rs` `Boot_Steps` `Find::Variable_Await_Import("result")`, `Place::After`).
 * - Records `performance.mark("land:wb:importDone")`.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `performance` global and on `// @ts-nocheck`; it records no duration and takes no timestamp argument.
 */

performance.mark("land:wb:importDone");
