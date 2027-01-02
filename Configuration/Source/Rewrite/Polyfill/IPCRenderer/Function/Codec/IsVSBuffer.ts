/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Codec/IsVSBuffer.ts: whether a value is a VSBuffer (or a VSBuffer-shaped wrapper).
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/Codec/IsVSBuffer
 */

/**
 * Whether a value is a VSBuffer (or a VSBuffer-shaped wrapper): a byte view
 * with a `byteLength`. `SerializeIPC` writes it as protocol type 3.
 */
export default (
	Value: unknown,
): Value is { buffer: Uint8Array; byteLength: number } => {
	if (typeof Value !== "object" || Value === null) return false;

	const Candidate = Value as { buffer?: unknown; byteLength?: unknown };

	return (
		ArrayBuffer.isView(Candidate.buffer) &&
		typeof Candidate.byteLength === "number"
	);
};
