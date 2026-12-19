// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Checkpoint/SharedProcessService.ts: CP3, the desktop shared-process-service checkpoint.
 *
 * @module Checkpoint/SharedProcessService
 *
 * ## Contract
 *
 * - Wraps the `new SharedProcessService(...)` expression in `workbench/electron-browser/desktop.main.js` with an IIFE that records `performance.mark("land:desktop:CP3:SharedProcessService")` and returns `__LAND_ANCHOR__` (mechanism: `Programs.rs` `Checkpoint_Steps` `Find::New_Expression("SharedProcessService")`, `Place::Wrap`).
 * - `__LAND_ANCHOR__` is the matched expression the compiler substitutes.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `performance` global, the free `__LAND_ANCHOR__` placeholder, and `// @ts-nocheck`.
 * - Records the mark before the wrapped expression evaluates; it does not measure its duration.
 */

(() => {
	performance.mark("land:desktop:CP3:SharedProcessService");

	return __LAND_ANCHOR__;
})();
