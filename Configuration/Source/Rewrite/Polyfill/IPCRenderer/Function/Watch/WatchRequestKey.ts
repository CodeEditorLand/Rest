/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Watch/WatchRequestKey.ts: the request id / handle slot of a VS Code file-watch call.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/Watch/WatchRequestKey
 */

/** The request id / handle slot of a VS Code file-watch call. */
export default (Body: unknown): string => {
	const Args = Array.isArray(Body) ? Body : [Body];

	if (typeof Args[1] === "string") return Args[1];

	if (typeof Args[0] === "string") return Args[0];

	return "";
};
