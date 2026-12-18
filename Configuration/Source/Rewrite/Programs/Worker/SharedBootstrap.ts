/*! Shared worker bootstrap */
// @ts-nocheck
/**
 * SharedBootstrap - the wrapper prepended to a shared worker.
 *
 * The classic polyfill plus the port handshake; `__LAND_SCRIPTS__` is replaced
 * by the `importScripts` lines for the entry point.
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
