/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/GetIPCRenderer.ts: get or create the IPC renderer singleton.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/GetIPCRenderer
 */

import IPCRendererImpl from "../Class/IPCRendererImpl.js";

import type IPCRenderer from "../Interface/IPCRenderer.js";

let ipcRendererInstance: IPCRendererImpl | null = null;

/**
 * Get or create the IPC renderer singleton
 */
export default (): IPCRenderer => {
	if (!ipcRendererInstance) {
		ipcRendererInstance = new IPCRendererImpl();
	}

	return ipcRendererInstance;
};
