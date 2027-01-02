/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Codec/BuildIPCMessage.ts: build a complete IPC message: serialize(header) + serialize(body).
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/Codec/BuildIPCMessage
 */

import SerializeIPC from "./SerializeIPC.js";

/** Build a complete IPC message: serialize(header) + serialize(body) */
export default (Header: unknown, Body: unknown): Uint8Array => {
	const H = SerializeIPC(Header);

	const B = SerializeIPC(Body);

	const Result = new Uint8Array(H.length + B.length);

	Result.set(H, 0);

	Result.set(B, H.length);

	return Result;
};
