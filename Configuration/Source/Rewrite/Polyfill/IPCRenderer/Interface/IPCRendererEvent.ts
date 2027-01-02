/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Interface/IPCRendererEvent.ts: the event object an `ipcRenderer` listener receives.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Interface/IPCRendererEvent
 */

/** The event object an `ipcRenderer` listener receives. */
export default interface IPCRendererEvent {
	/** Send a message back on `<Channel>`. */
	sender: { send: (Channel: string, ...Args: unknown[]) => void };

	/** Numeric id of the sender. */
	senderId: number;

	/** Whether the sender is the main frame. */
	senderIsMainFrame: boolean;

	/** Message ports carried by the event. */
	ports: unknown[];
}
