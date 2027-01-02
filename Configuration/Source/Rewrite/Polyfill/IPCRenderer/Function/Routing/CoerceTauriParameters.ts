/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Routing/CoerceTauriParameters.ts: coerce the ChannelClient body into Mountain's positional parameter list.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/Routing/CoerceTauriParameters
 */

import ResolveRoute from "@codeeditorland/wind/Target/IPC/ChannelRoute.js";

import WatchHandles from "../../Value/WatchHandles.js";

import ToTauriValue from "./ToTauriValue.js";

/**
 * Mountain's `MountainIPCInvoke` expects a positional `Vec<Value>` in
 * the `params` field. VS Code's ChannelClient sends the single `arg`
 * object as the body - wrap it in a one-element array so the Mountain
 * handler receives the argument at index 0. Methods whose handler
 * takes no arguments collapse to `[]`.
 *
 * The file-system `watch`/`unwatch` methods need one adaptation:
 * `DiskFileSystemProviderClient` sends `[sessionId, requestId, resource,
 * options]` and `[sessionId, requestId]`. Mountain's `file:watch` accepts that
 * four-argument shape (returning a session-scoped `<sessionId>:<requestId>`
 * handle) and `file:unwatch` reads `[handle]`; `unwatch` resolves the
 * remembered handle for the request id here so every other channel keeps the
 * generic shape.
 */
export default (
	Channel: string,

	Method: string,

	Body: unknown,
): unknown[] => {
	if (Body === undefined || Body === null) {
		return [];
	}

	const Prefix = ResolveRoute(Channel);

	if (Prefix === "file" && Method === "watch") {
		// Pass VS Code's `[sessionId, requestId, resource, options]` through so
		// Mountain's `file:watch` can return a session-scoped handle
		// (`<sessionId>:<requestId>`) that file-change filtering can match.
		return (Array.isArray(Body) ? Body : [Body]).map(ToTauriValue);
	}

	if (Prefix === "file" && Method === "unwatch") {
		const Args = Array.isArray(Body) ? Body : [Body];

		if (Args.length >= 2 && typeof Args[1] === "string") {
			const Handle = WatchHandles.get(Args[1]);

			if (Handle !== undefined) {
				WatchHandles.delete(Args[1]);

				return [Handle];
			}

			// The watch call never reached Mountain (or failed); unwatch has
			// nothing to release and Mountain's handler treats an empty token
			// as a no-op ack.
			return [];
		}

		return Args.map(ToTauriValue);
	}

	return (Array.isArray(Body) ? Body : [Body]).map(ToTauriValue);
};
