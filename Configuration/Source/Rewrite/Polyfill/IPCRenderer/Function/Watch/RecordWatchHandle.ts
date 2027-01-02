/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Watch/RecordWatchHandle.ts: remember the handle Mountain returned for a VS Code watch request id.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/Watch/RecordWatchHandle
 */

import WatchHandles from "../../Value/WatchHandles.js";

import WatchRequestKey from "./WatchRequestKey.js";

/** Remember the handle Mountain returned for a VS Code watch request id. */
export default (Body: unknown, Result: unknown): void => {
	const Key = WatchRequestKey(Body);

	if (!Key) return;

	if (typeof Result === "string" || typeof Result === "number") {
		WatchHandles.set(Key, String(Result));
	}
};
