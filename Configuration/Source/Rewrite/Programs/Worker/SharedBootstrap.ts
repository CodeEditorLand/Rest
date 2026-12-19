// @ts-nocheck
/*! Shared worker bootstrap */
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Worker/SharedBootstrap.ts: the wrapper prepended to a shared worker.
 *
 * @module Worker/SharedBootstrap
 *
 * ## Contract
 *
 * - Sets `self.onconnect` to take `event.ports[0]`, forward its messages to `self` as `MessageEvent`s, and call `port.start()`.
 * - Installs `self.globalThis = self` when `globalThis` is undefined (mechanism: `typeof globalThis === 'undefined'` guard).
 * - `__LAND_SCRIPTS__` is replaced with the single `importScripts('<Entry>')` line for the entry point (mechanism: `Programs.rs` `Worker_Shared_Bootstrap` / `Fill_Scripts`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the shared-worker `self` global and on `// @ts-nocheck`.
 * - Handles only `event.ports[0]` and loads no caller scripts.
 */

self.onconnect = function (event) {

	const port = event.ports[0];

	port.onmessage = function (event) {
		self.dispatchEvent(new MessageEvent('message', event));
	};

	port.start();
};

(function () {
	if (typeof globalThis === 'undefined') {
		self.globalThis = self;
	}
})();

__LAND_SCRIPTS__
