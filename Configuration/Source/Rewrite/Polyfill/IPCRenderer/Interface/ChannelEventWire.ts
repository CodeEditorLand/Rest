/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Interface/ChannelEventWire.ts: one channel event wire: a Tauri event name and an optional payload reshaper.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Interface/ChannelEventWire
 */

/** One channel event wire: a Tauri event name and an optional payload reshaper. */
export default interface ChannelEventWire {
	/** Tauri event name. */
	Channel: string;

	/** Optional payload reshaper; `undefined` means the payload is dropped. */
	Map?: (Payload: unknown, Argument?: unknown) => unknown;
}
