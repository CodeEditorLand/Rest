// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Boot/ResolveConfig.ts: performance mark before the window configuration resolves.
 *
 * @module Boot/ResolveConfig
 *
 * ## Contract
 *
 * - Inserted before `const configuration = await resolveWindowConfiguration();` in `vs/code/electron-browser/workbench/workbench.js` (mechanism: `Programs.rs` `Boot_Steps` `Find::Variable_Await_Call("configuration", "resolveWindowConfiguration")`, `Place::Before`).
 * - Records `performance.mark("land:wb:resolveConfig")`.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `performance` global and on `// @ts-nocheck`; it records no duration and takes no timestamp argument.
 */

performance.mark("land:wb:resolveConfig");
