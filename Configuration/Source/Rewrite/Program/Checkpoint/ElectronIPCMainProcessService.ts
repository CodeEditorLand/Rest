// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Checkpoint/ElectronIPCMainProcessService.ts: CP1, the first desktop main-process checkpoint.
 *
 * @module Checkpoint/ElectronIPCMainProcessService
 *
 * ## Contract
 *
 * - Wraps the `new ElectronIPCMainProcessService(...)` expression in `workbench/electron-browser/desktop.main.js` with an IIFE that records `performance.mark("land:desktop:CP1:MainProcessService")` and returns `__LAND_ANCHOR__` (mechanism: `Programs.rs` `Checkpoint_Steps` `Find::New_Expression("ElectronIPCMainProcessService")`, `Place::Wrap`).
 * - `__LAND_ANCHOR__` is the matched expression the compiler substitutes.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `performance` global, the free `__LAND_ANCHOR__` placeholder, and `// @ts-nocheck`.
 * - Records the mark before the wrapped expression evaluates; it does not measure its duration.
 */

(() => {
	performance.mark("land:desktop:CP1:MainProcessService");

	return __LAND_ANCHOR__;
})();
