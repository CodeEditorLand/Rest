/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Value/InternalVSCodeChannels.ts: control channels served internally by this polyfill, never by a Tauri event.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Value/InternalVSCodeChannels
 */

/** Control channels served internally by this polyfill, never by a Tauri event. */
const InternalVSCodeChannels: ReadonlySet<string> = new Set([
	"vscode:hello",

	"vscode:message",

	"vscode:createSharedProcessChannelConnection",

	"vscode:createSharedProcessChannelConnectionResult",
]);

export default InternalVSCodeChannels;
