/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Interface/IPCRenderer.ts: the subset of Electron's `ipcRenderer` this shim provides.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Interface/IPCRenderer
 */

import type IPCRendererEvent from "./IPCRendererEvent.js";

/** The subset of Electron's `ipcRenderer` this shim provides. */
export default interface IPCRenderer {
	/** Send a message on `<Channel>`. */
	send(Channel: string, ...Args: unknown[]): void;

	/** Unsupported synchronous send; returns `undefined`. */
	sendSync(_Channel: string, ..._Args: unknown[]): unknown;

	/** Register a listener for `<Channel>`. */
	on(
		Channel: string,

		Listener: (Event: IPCRendererEvent, ...Args: unknown[]) => void,
	): this;

	/** Register a listener that is removed after its first call. */
	once(
		Channel: string,

		Listener: (Event: IPCRendererEvent, ...Args: unknown[]) => void,
	): this;

	/** Remove one listener from `<Channel>`. */
	removeListener(
		Channel: string,

		Listener: (Event: IPCRendererEvent, ...Args: unknown[]) => void,
	): this;

	/** Remove every listener for `<Channel>`, or for all channels when omitted. */
	removeAllListeners(Channel?: string): this;

	/** Invoke `<Channel>` with `<Args>` and pass the reply or `{ error }` to `<Callback>`. */
	sendTo(
		Channel: string,

		Args: unknown[],

		Callback: (Reply: unknown) => void,
	): void;

	/** Register a handler for replies on `<Channel>`. */
	onReply(Channel: string, Handler: (Reply: unknown) => void): void;
}
