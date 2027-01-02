/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Value/VSCodeEventWires.ts: Electron main-to-renderer channels whose Tauri event wire differs from their name.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Value/VSCodeEventWires
 */

import type ChannelEventWire from "../Interface/ChannelEventWire.js";

/** Electron main-to-renderer channels whose Tauri event wire differs from their name. */
const VSCodeEventWires: Record<string, ChannelEventWire> = {
	"vscode:runAction": {
		Channel: "sky://command/execute",

		Map: (Payload) => {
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
	},

	"vscode:showInfoMessage": {
		Channel: "sky://notification/show",

		Map: (Payload) => {
			const Obj = Payload as { message?: unknown } | null | undefined;

			return Obj && typeof Obj.message === "string"
				? Obj.message
				: undefined;
		},
	},
};

export default VSCodeEventWires;
