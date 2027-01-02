/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/ChannelEvent/SubscribeChannelEvent.ts: subscribe one channel event through the extras/bridge table.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/ChannelEvent/SubscribeChannelEvent
 */

/** Subscribe one channel event through the extras/bridge table. */
export default async (
	Channel: string,

	Event: string,

	OnFire: (Payload: unknown) => void,

	Argument?: unknown,
): Promise<() => void> => {
	const Wire = (await import("./ResolveChannelEvent.js")).default(
		Channel,
		Event,
	);

	if (!Wire) return () => {};

	return (await import("./SubscribeWire.js")).default(Wire, OnFire, Argument);
};
