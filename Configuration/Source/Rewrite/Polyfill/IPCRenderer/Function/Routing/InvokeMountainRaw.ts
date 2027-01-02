/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Routing/InvokeMountainRaw.ts: invoke one Mountain method with the positional parameter list Mountain's dispatcher expects.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/Routing/InvokeMountainRaw
 */

import { InvokeMountain } from "../../../Tauri.js";

/**
 * Direct `MountainIPCInvoke` call with the positional parameter list
 * Mountain's dispatcher expects: `{ method, params: [...] }`. Used by the
 * binary IPC bridge (where VS Code's ChannelClient has already produced the
 * positional argument list) and by the direct `send`/`invoke` channels.
 */
export default async <T>(
	Method: string,

	Parameters: unknown[],
): Promise<T> => {
	return await InvokeMountain<T>(Method, Parameters);
};
