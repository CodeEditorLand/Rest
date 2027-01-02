/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Codec/SerializeIPC.ts: serialize one value into VS Code's binary IPC format.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/Codec/SerializeIPC
 */

import { EncodeBoundaryJSON } from "@codeeditorland/common/Target/Function/Boundary.js";

import TextEncoderInstance from "../../Value/TextEncoderInstance.js";

import IsVSBuffer from "./IsVSBuffer.js";

/**
 * Serialize one value into VS Code's binary IPC format. Speaks the same
 * protocol as ipc.js ChannelServer/ChannelClient.
 *
 * DataType enum: Undefined=0, String=1, Buffer=2, VSBuffer=3, Array=4, Object=5, Int=6
 * RequestType: Promise=100, PromiseCancel=101, EventListen=102, EventDispose=103
 * ResponseType: Initialize=200, PromiseSuccess=201, PromiseError=202, PromiseErrorObj=203, EventFire=204
 */
export default (Data: unknown): Uint8Array => {
	const Parts: Uint8Array[] = [];

	function WriteBytes(Type: number, Bytes: Uint8Array): void {
		Parts.push(new Uint8Array([Type]));

		WriteVQL(Bytes.byteLength);

		Parts.push(Bytes);
	}

	function Write(Value: unknown): void {
		if (Value === undefined) {
			Parts.push(new Uint8Array([0])); // Undefined
		} else if (typeof Value === "string") {
			WriteBytes(1, TextEncoderInstance.encode(Value)); // String
		} else if (ArrayBuffer.isView(Value)) {
			// Native Buffer (type 2): Uint8Array and friends.
			WriteBytes(
				2,

				new Uint8Array(
					Value.buffer,

					Value.byteOffset,

					Value.byteLength,
				),
			);
		} else if (Value instanceof ArrayBuffer) {
			WriteBytes(2, new Uint8Array(Value));
		} else if (IsVSBuffer(Value)) {
			// VSBuffer (type 3): the workbench's buffer wrapper.
			WriteBytes(3, Value.buffer.subarray(0, Value.byteLength));
		} else if (Array.isArray(Value)) {
			Parts.push(new Uint8Array([4])); // Array

			WriteVQL(Value.length);

			for (const Item of Value) Write(Item);
		} else if (typeof Value === "number" && (Value | 0) === Value) {
			Parts.push(new Uint8Array([6])); // Int

			WriteVQL(Value);
		} else {
			const Encoded = TextEncoderInstance.encode(
				EncodeBoundaryJSON(Value),
			);

			Parts.push(new Uint8Array([5])); // Object

			WriteVQL(Encoded.length);

			Parts.push(Encoded);
		}
	}

	function WriteVQL(Value: number): void {
		const Bytes: number[] = [];

		let V = Value >>> 0;

		while (V > 0x7f) {
			Bytes.push((V & 0x7f) | 0x80);

			V >>>= 7;
		}

		Bytes.push(V & 0x7f);

		Parts.push(new Uint8Array(Bytes));
	}

	Write(Data);

	let Total = 0;

	for (const P of Parts) Total += P.length;

	const Result = new Uint8Array(Total);

	let Offset = 0;

	for (const P of Parts) {
		Result.set(P, Offset);

		Offset += P.length;
	}

	return Result;
};
