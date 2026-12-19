// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Checkpoint/FileService.ts: CP4, the desktop file-service checkpoint.
 *
 * @module Checkpoint/FileService
 *
 * ## Contract
 *
 * - Wraps the `new FileService(...)` expression in `workbench/electron-browser/desktop.main.js` with an IIFE that records `performance.mark("land:desktop:CP4:FileService")` and returns `__LAND_ANCHOR__` (mechanism: `Programs.rs` `Checkpoint_Steps` `Find::New_Expression("FileService")`, `Place::Wrap`).
 * - `__LAND_ANCHOR__` is the matched expression the compiler substitutes.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `performance` global, the free `__LAND_ANCHOR__` placeholder, and `// @ts-nocheck`.
 * - Records the mark before the wrapped expression evaluates; it does not measure its duration.
 */

(() => {
	performance.mark("land:desktop:CP4:FileService");

	return __LAND_ANCHOR__;
})();
