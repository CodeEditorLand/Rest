/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Value/VSCodeSendCommands.ts: `vscode:*` control channels forwarded to real Mountain `nativeHost:*` handlers.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Value/VSCodeSendCommands
 */

/** `vscode:*` control channels forwarded to real Mountain `nativeHost:*` handlers. */
const VSCodeSendCommands: Record<string, string> = {
	"vscode:openDevTools": "nativeHost:openDevTools",

	"vscode:reloadWindow": "nativeHost:reload",

	"vscode:toggleDevTools": "nativeHost:toggleDevTools",
};

export default VSCodeSendCommands;
