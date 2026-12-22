// @ts-nocheck
/**
 * # Rest/Configuration/Source/CLI/Run/Watch/Inject/LiveReload.ts: the live-reload EventSource client.
 *
 * @module CLI/Run/Watch/Inject/LiveReload
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/CLI/Run/Watch/Inject/LiveReload.js`; `Inject.rs` includes that
 *   output and replaces `__LAND_PORT__` with the watch server port.
 * - Opens an `EventSource` against `https://127.0.0.1:<Port>/events` and
 *   reloads the page on every message.
 *
 * ## Limits
 *
 * - The page's CSP must allow inline scripts (Land's CSP does).
 */

(function () {
	try {
		var E = new EventSource("https://127.0.0.1:__LAND_PORT__/events");

		E.onmessage = function () {
			window.location.reload();
		};
	} catch (_) {}
})();
