/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Codec/DecodeWireBuffer.ts: decode a base64 wire buffer; legacy number arrays stay accepted.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/Codec/DecodeWireBuffer
 */

import DecodeBase64 from "@codeeditorland/common/Target/Function/DecodeBase64.js";

/** Decode a base64 wire buffer; legacy number arrays stay accepted. */
export default (Value: unknown): Uint8Array | null => {
	if (Array.isArray(Value)) return new Uint8Array(Value as number[]);

	if (typeof Value === "string") {
		const Decoded = DecodeBase64(Value);

		if (!Decoded) throw new Error("IPCRenderer:Base64DecodeFailed");

		return Decoded;
	}

	if (Value instanceof Uint8Array) return Value;

	return null;
};
