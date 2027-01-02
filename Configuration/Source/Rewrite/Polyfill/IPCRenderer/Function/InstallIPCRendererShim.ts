/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/InstallIPCRendererShim.ts: install the IPC renderer into `window.vscode.ipcRenderer` and `window.__IPC_RENDERER__`.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/InstallIPCRendererShim
 */

import { Claim } from "../../Claim.js";

import ServedSharedProcessNonces from "../Value/ServedSharedProcessNonces.js";

import SharedProcessResponseChannel from "../Value/SharedProcessResponseChannel.js";

import UtilityProcessWorkerResponseChannel from "../Value/UtilityProcessWorkerResponseChannel.js";

import ServeSharedProcessPort from "./SharedProcess/ServeSharedProcessPort.js";

import getIPCRenderer from "./GetIPCRenderer.js";

import type IPCRenderer from "../Interface/IPCRenderer.js";

/**
 * Install the IPC renderer into `window.vscode.ipcRenderer` and
 * `window.__IPC_RENDERER__`; a second call is a no-op.
 */
export default (): void => {
	if (!Claim("__IPC_RENDERER_SHIM_INSTALLED__")) {
		return;
	}

	// Create IPC renderer instance
	const ipcRenderer = getIPCRenderer();

	// Attach to window.vscode if available
	if (
		typeof (window as unknown as { vscode?: Record<string, unknown> })
			.vscode !== "undefined"
	) {
		(
			window as unknown as { vscode?: { ipcRenderer?: IPCRenderer } }
		).vscode!.ipcRenderer = ipcRenderer;
	}

	// Also make available globally for easier access
	(window as unknown as { __IPC_RENDERER__?: IPCRenderer }).__IPC_RENDERER__ =
		ipcRenderer;

	// Serve the shared-process MessagePort handshake in the preload's
	// `ipcMessagePort.acquire`: Wind's acquire posts a port for every response
	// channel but only serves the extension-host one, leaving the shared
	// process port dead (built-in extensions never load). For the shared
	// process response channel, serve the port end ourselves and post the
	// other end with the nonce.
	const VSCodeGlobal = (
		window as unknown as {
			vscode?: {
				ipcMessagePort?: {
					acquire?: (ResponseChannel: string, Nonce: string) => void;
				};
			};
		}
	).vscode;

	const MessagePortAPI = VSCodeGlobal?.ipcMessagePort;

	if (MessagePortAPI && typeof MessagePortAPI.acquire === "function") {
		const OriginalAcquire = MessagePortAPI.acquire.bind(MessagePortAPI);

		MessagePortAPI.acquire = (ResponseChannel: string, Nonce: string) => {
			if (
				ResponseChannel === SharedProcessResponseChannel ||
				ResponseChannel === UtilityProcessWorkerResponseChannel
			) {
				ServedSharedProcessNonces.add(Nonce);

				const { port1, port2 } = new MessageChannel();

				ServeSharedProcessPort(port1);

				window.postMessage(Nonce, "*", [port2]);

				return;
			}

			return OriginalAcquire(ResponseChannel, Nonce);
		};
	}
};
