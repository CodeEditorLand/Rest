/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Codec/BufferValue.ts: a VSBuffer-shaped wrapper over bytes (`SerializeIPC` emits type 3).
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/Codec/BufferValue
 */

/** A VSBuffer-shaped wrapper over bytes (`SerializeIPC` emits type 3). */
export default (Bytes: Uint8Array): {
	buffer: Uint8Array;

	byteLength: number;
} => {
	return { buffer: Bytes, byteLength: Bytes.byteLength };
};
