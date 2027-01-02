/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Codec/ParseIPCMessage.ts: parse an incoming IPC message into header + body.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/Codec/ParseIPCMessage
 */

import {
	DecodeBoundaryJSON,
	FailBoundary,
} from "@codeeditorland/common/Target/Function/Boundary.js";

import TextDecoderInstance from "../../Value/TextDecoderInstance.js";

/** Parse an incoming IPC message into header + body */
export default (Buffer: ArrayBuffer): {
	Header: unknown;

	Body: unknown;
} => {
	const View = new Uint8Array(Buffer);

	let Position = 0;

	function ReadVQL(): number {
		let Value = 0;

		for (let N = 0; ; N += 7) {
			const Byte = View[Position++] ?? 0;

			Value |= (Byte & 0x7f) << N;

			if (!(Byte & 0x80)) return Value;
		}
	}

	function Read(): unknown {
		switch (View[Position++]) {
			case 0:
				return undefined;

			case 1: {
				const Length = ReadVQL();

				const DecodedText = TextDecoderInstance.decode(
					View.slice(Position, Position + Length),
				);

				Position += Length;

				return DecodedText;
			}

			case 2:
			case 3: {
				const Length = ReadVQL();

				Position += Length;

				return View.slice(Position - Length, Position);
			}

			case 4: {
				const Length = ReadVQL();

				const Arr: unknown[] = [];

				for (let I = 0; I < Length; I++) Arr.push(Read());

				return Arr;
			}

			case 5: {
				const Length = ReadVQL();

				const DecodedText = TextDecoderInstance.decode(
					View.slice(Position, Position + Length),
				);

				Position += Length;

				const Decoded = DecodeBoundaryJSON(DecodedText);

				if (!Decoded.Accept) {
					return FailBoundary(
						Decoded.Diagnostic.Body.Path,

						Decoded.Diagnostic.Body.Message,

						Decoded.Diagnostic.Body.Code,
					);
				}

				return Decoded.Value;
			}

			case 6:
				return ReadVQL();

			default:
				return undefined;
		}
	}

	const Header = Read();

	const Body = Read();

	return { Body, Header };
};
