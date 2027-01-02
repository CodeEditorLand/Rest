/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Codec/ShapeBinaryResult.ts: reshape a Mountain filesystem result into the wire shape VS Code's `DiskFileSystemProviderClient` expects.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/Codec/ShapeBinaryResult
 */

import BufferValue from "./BufferValue.js";

import DecodeWireBuffer from "./DecodeWireBuffer.js";

/**
 * Reshape a Mountain filesystem result into the wire shape VS Code's
 * `DiskFileSystemProviderClient` expects:
 * - `readFile` / `read` returning `{ buffer: string | number[] }` becomes a bare
 *   VSBuffer (protocol type 3);
 * - fd `read` returning `{ buffer, bytesRead }` becomes `[VSBuffer, bytesRead]`.
 */
export default (Method: string, Result: unknown): unknown => {
	if (Method !== "readFile" && Method !== "read") return Result;

	if (Result === null || typeof Result !== "object") return Result;

	const Obj = Result as { buffer?: unknown; bytesRead?: unknown };

	const Decoded = DecodeWireBuffer(Obj.buffer);

	if (Decoded === null) return Result;

	const Wrapped = BufferValue(Decoded);

	if (Method === "read" && typeof Obj.bytesRead === "number") {
		return [Wrapped, Obj.bytesRead];
	}

	return Wrapped;
};
