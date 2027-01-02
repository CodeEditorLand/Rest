/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Routing/MapChannelMethodToTauri.ts: map a VS Code ChannelClient `(channel, method)` pair to a Mountain Tauri command name.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/Routing/MapChannelMethodToTauri
 */

import ResolveRoute from "@codeeditorland/wind/Target/IPC/ChannelRoute.js";

/**
 * Map a VS Code ChannelClient `(channel, method)` pair to a Mountain
 * Tauri command name. Returns `null` when the pair has no Mountain route and
 * falls through to the refusal sentinel in `getStubResponse`.
 *
 * The workbench reaches this code path when it invokes `getChannel(X)`
 * on its `MainProcessService` (bundled by VS Code, uses Electron-style
 * binary IPC). Without this routing, filesystem, storage, and
 * configuration ops all resolved to synthetic stubs - the explorer
 * showed nothing, search never left the workbench, and workspace
 * state was not persisted.
 *
 * Route prefixes come from `ResolveRoute` (Wind's `IPC/ChannelRoute.ts`),
 * which derives them from the generated `Channel` registry - the same
 * definition `TauriMainProcessService` uses.
 */
export default (
	Channel: string,

	Method: string,
): string | null => {
	const Prefix = ResolveRoute(Channel);

	if (!Prefix) {
		return null;
	}

	return `${Prefix}:${Method}`;
};
