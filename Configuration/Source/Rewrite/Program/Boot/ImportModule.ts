// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Boot/ImportModule.ts: performance mark before the workbench module import.
 *
 * @module Boot/ImportModule
 *
 * ## Contract
 *
 * - Inserted before `const result = await import(workbenchUrl);` in `vs/code/electron-browser/workbench/workbench.js` (mechanism: `Programs.rs` `Boot_Steps` `Find::Variable_Await_Import("result")`, `Place::Before`).
 * - Records `performance.mark("land:wb:importModule")`.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `performance` global and on `// @ts-nocheck`; it records no duration and takes no timestamp argument.
 */

performance.mark("land:wb:importModule");
