/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/ChannelEvent/ResolveChannelEvent.ts: look up one channel event wire in Wind's generated bridge.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/ChannelEvent/ResolveChannelEvent
 */

import ChannelEventBridge from "@codeeditorland/wind/Target/IPC/ChannelEvent.js";

import type ChannelEventWire from "../../Interface/ChannelEventWire.js";

/** Look up one channel event wire in Wind's generated bridge. */
export default (
	Channel: string,

	Event: string,
): ChannelEventWire | undefined => {
	return (
		ChannelEventBridge as unknown as Record<
			string,
			Record<string, ChannelEventWire>
		>
	)[Channel]?.[Event];
};
