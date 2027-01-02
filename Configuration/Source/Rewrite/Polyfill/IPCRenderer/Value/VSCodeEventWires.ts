/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Value/VSCodeEventWires.ts: Electron main-to-renderer channels whose Tauri event wire differs from their name.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Value/VSCodeEventWires
 */

import type ChannelEventWire from "../Interface/ChannelEventWire.js";

import { VSCodeEventWireChannels } from "../Generated/DescriptorTables.js";

type GeneratedEventChannel = keyof typeof VSCodeEventWireChannels;

/** Authored payload reshapers keyed exactly by the generated Descriptor event rows; extra or missing keys are type errors. */
const Reshapers: Record<GeneratedEventChannel, (Payload: unknown, Argument?: unknown) => unknown> = {
	"vscode:runAction": (Payload) => {
		const Obj = Payload as
			| {
					Payload?: { args?: unknown; id?: unknown };

					args?: unknown;

					id?: unknown;
			  }
			| null
			| undefined;

		const Inner = Obj?.Payload ?? Obj;

		if (!Inner || typeof Inner.id !== "string") return undefined;

		const Args = Inner.args;

		return {
			args: Array.isArray(Args)
				? Args
				: Args === undefined || Args === null
					? []
					: [Args],

			from: "api",

			id: Inner.id,
		};
	},

	"vscode:showInfoMessage": (Payload) => {
		const Obj = Payload as { message?: unknown } | null | undefined;

		return Obj && typeof Obj.message === "string"
			? Obj.message
			: undefined;
	},
};

/** Electron main-to-renderer channels whose Tauri event wire differs from their name. */
const VSCodeEventWires: Record<string, ChannelEventWire> = {};

for (const Name of Object.keys(VSCodeEventWireChannels) as GeneratedEventChannel[]) {
	VSCodeEventWires[Name] = {
		Channel: VSCodeEventWireChannels[Name],
		Map: Reshapers[Name],
	};
}

export default VSCodeEventWires;
