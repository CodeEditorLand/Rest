// @ts-nocheck
/*! Classic worker bootstrap */
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Worker/ClassicBootstrap.ts: the wrapper prepended to a classic worker.
 *
 * @module Worker/ClassicBootstrap
 *
 * ## Contract
 *
 * - Installs `self.globalThis = self` when `globalThis` is undefined (mechanism: `typeof globalThis === 'undefined'` guard).
 * - `__LAND_SCRIPTS__` is replaced with one `importScripts('<Specifier>')` line per caller script followed by the entry point (mechanism: `Programs.rs` `Worker_Classic_Bootstrap` / `Fill_Scripts`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the worker `self` global and on `// @ts-nocheck`.
 * - Does not load ES modules or polyfill `MessageChannel`/`MessagePort`; those are the module-worker bootstrap's job.
 */

(function () {
	if (typeof globalThis === 'undefined') {
		self.globalThis = self;
	}
})();

__LAND_SCRIPTS__
