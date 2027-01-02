/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Routing/ToTauriValue.ts: convert binary values inside one Mountain parameter to the `{buffer: number[]}` shape Mountain's handlers read.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/Routing/ToTauriValue
 */

/**
 * Convert binary values inside one Mountain parameter to the `{buffer:
 * number[]}` shape Mountain's handlers read (`FileWriteNative`): a binary
 * frame parsed off the wire is a `Uint8Array`, which JSON cannot carry as
 * bytes.
 */
export default (Value: unknown): unknown => {
	if (ArrayBuffer.isView(Value)) {
		return {
			buffer: Array.from(
				new Uint8Array(
					Value.buffer,

					Value.byteOffset,

					Value.byteLength,
				),
			),
		};
	}

	if (Value instanceof ArrayBuffer) {
		return { buffer: Array.from(new Uint8Array(Value)) };
	}

	if (Array.isArray(Value)) return Value.map(ToTauriValue);

	if (Value !== null && typeof Value === "object") {
		const Out: Record<string, unknown> = {};

		for (const [Key, Each] of Object.entries(Value)) {
			Out[Key] = ToTauriValue(Each);
		}

		return Out;
	}

	return Value;
};
