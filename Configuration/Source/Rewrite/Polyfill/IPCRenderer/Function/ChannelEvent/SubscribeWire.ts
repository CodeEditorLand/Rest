/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/ChannelEvent/SubscribeWire.ts: subscribe one Tauri event wire and return a synchronous release function.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/ChannelEvent/SubscribeWire
 */

import { TauriEventListen } from "../../../Tauri.js";

import type ChannelEventWire from "../../Interface/ChannelEventWire.js";

/**
 * Subscribe one Tauri event wire and return a synchronous release function.
 * The release is idempotent and also handles disposal before
 * `TauriEventListen` resolves.
 */
export default (
	Wire: ChannelEventWire,

	OnFire: (Payload: unknown) => void,

	Argument?: unknown,
): () => void => {
	let Disposed = false;

	let Unlisten: (() => void) | null = null;

	void TauriEventListen(Wire.Channel, (Payload) => {
		if (Disposed) return;

		const Mapped = Wire.Map ? Wire.Map(Payload, Argument) : Payload;

		if (Mapped === undefined) return;

		OnFire(Mapped);
	})
		.then((Release) => {
			if (Disposed) {
				Release();

				return;
			}

			Unlisten = Release;
		})
		.catch(() => {});

	return () => {
		if (Disposed) return;

		Disposed = true;

		Unlisten?.();

		Unlisten = null;
	};
};
