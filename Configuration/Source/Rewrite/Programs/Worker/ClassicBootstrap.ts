/*! Classic worker bootstrap */
// @ts-nocheck
/**
 * ClassicBootstrap - the wrapper prepended to a classic worker.
 *
 * `__LAND_SCRIPTS__` is replaced by the `importScripts` lines for the caller's
 * scripts and the entry point.
 */

(function () {
	if (typeof globalThis === 'undefined') {
		self.globalThis = self;
	}
})();

__LAND_SCRIPTS__
