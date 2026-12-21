// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Checkpoint/NativeWorkbenchEnvironmentService.ts: CP2, the desktop environment-service checkpoint.
 *
 * @module Checkpoint/NativeWorkbenchEnvironmentService
 *
 * ## Contract
 *
 * - Wraps the `new NativeWorkbenchEnvironmentService(...)` expression in `workbench/electron-browser/desktop.main.js` with an IIFE that records `performance.mark("land:desktop:CP2:EnvironmentService")` and returns `__LAND_ANCHOR__` (mechanism: `Programs.rs` `Checkpoint_Steps` `Find::New_Expression("NativeWorkbenchEnvironmentService")`, `Place::Wrap`).
 * - `__LAND_ANCHOR__` is the matched expression the compiler substitutes.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `performance` global, the free `__LAND_ANCHOR__` placeholder, and `// @ts-nocheck`.
 * - Records the mark before the wrapped expression evaluates; it does not measure its duration.
 */

(() => {
	performance.mark("land:desktop:CP2:EnvironmentService");

	return __LAND_ANCHOR__;
})();
