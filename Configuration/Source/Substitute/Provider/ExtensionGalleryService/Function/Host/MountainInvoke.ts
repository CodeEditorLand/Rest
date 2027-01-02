// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Host/MountainInvoke.ts: invoke one Mountain method through `MountainIPCInvoke`.
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Host/MountainInvoke
 */

import FindInvoke from "./FindInvoke.js";

/** Invoke one Mountain method through `MountainIPCInvoke`. */
export default async (Method, Params) => {
	const Invoke = FindInvoke();

	if (!Invoke) {
		throw new Error(`Mountain IPC unavailable for ${Method}`);
	}

	return await Invoke("MountainIPCInvoke", {
		method: Method,
		params: Params,
	});
};
