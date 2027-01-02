/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/ChannelEvent/SubscribeChannelEvent.ts: subscribe one channel event through the extras/bridge table.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/ChannelEvent/SubscribeChannelEvent
 */

import ResolveChannelEvent from "./ResolveChannelEvent.js";

import SubscribeWire from "./SubscribeWire.js";

/** Subscribe one channel event through the extras/bridge table. */
export default (
	Channel: string,

	Event: string,

	OnFire: (Payload: unknown) => void,

	Argument?: unknown,
): () => void => {
	const Wire = ResolveChannelEvent(Channel, Event);

	if (!Wire) return () => {};

	return SubscribeWire(Wire, OnFire, Argument);
};
