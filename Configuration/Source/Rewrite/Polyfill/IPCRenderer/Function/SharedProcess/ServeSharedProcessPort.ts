/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/SharedProcess/ServeSharedProcessPort.ts: serve one MessagePort end as a VS Code binary-IPC channel server.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Function/SharedProcess/ServeSharedProcessPort
 */

import BuildIPCMessage from "../Codec/BuildIPCMessage.js";

import ParseIPCMessage from "../Codec/ParseIPCMessage.js";

import ShapeBinaryResult from "../Codec/ShapeBinaryResult.js";

import SubscribeChannelEvent from "../ChannelEvent/SubscribeChannelEvent.js";

import CoerceTauriParameters from "../Routing/CoerceTauriParameters.js";

import InvokeMountainRaw from "../Routing/InvokeMountainRaw.js";

import MapChannelMethodToTauri from "../Routing/MapChannelMethodToTauri.js";

import RecordWatchHandle from "../Watch/RecordWatchHandle.js";

/**
 * Serve one MessagePort end as a VS Code binary-IPC channel server: decode each
 * frame (`ParseIPCMessage`), route `<channel>:<method>` to `MountainIPCInvoke`
 * and post back a PromiseSuccess (201) or PromiseError (202) frame.
 *
 * The Electron workbench reaches the shared process through a MessagePort
 * (`SharedProcessService.getChannel('extensions')`); in Tauri there is no
 * shared process, so the polyfill answers the port itself and forwards the
 * channel methods to Mountain's handlers.
 */
export default (Port: MessagePort): void => {
	/** EventListen request id to its release, for this port only. */
	const Subscriptions: Map<number, () => void> = new Map();

	Port.onmessage = async (Event: MessageEvent) => {
		try {
			// Probe counters for diagnostics: how many frames reached this port
			// and which channel:method pairs they carried.
			const Probe: { Frames: number; Calls: string[] } = ((
				window as unknown as {
					__LAND_SHARED_PROCESS__?: {
						Frames: number;

						Calls: string[];
					};
				}
			).__LAND_SHARED_PROCESS__ ??= { Calls: [], Frames: 0 });

			Probe.Frames += 1;

			// VS Code's MessagePort protocol posts the VSBuffer's `Uint8Array`
			// (`message.buffer`), not a bare ArrayBuffer; accept both.
			const Raw = Event.data;

			const Buffer =
				Raw instanceof ArrayBuffer
					? Raw
					: ArrayBuffer.isView(Raw)
						? (Raw.buffer.slice(
								Raw.byteOffset,

								Raw.byteOffset + Raw.byteLength,
							) as ArrayBuffer)
						: null;

			if (!Buffer) return;

			const { Header, Body } = ParseIPCMessage(Buffer);

			const HeaderArr = Header as number[];

			if (!Array.isArray(HeaderArr)) return;

			const RequestID = Number(HeaderArr[1] ?? 0);

			const ChannelName = String(HeaderArr[2] ?? "");

			const MethodName = String(HeaderArr[3] ?? "");

			// RequestType.EventListen = 102
			if (HeaderArr[0] === 102) {
				const Release = await SubscribeChannelEvent(
					ChannelName,

					MethodName,

					(Payload) => {
						Port.postMessage(
							BuildIPCMessage([204, RequestID], Payload),
						);
					},

					Body,
				);

				Subscriptions.set(RequestID, Release);

				return;
			}

			// RequestType.EventDispose = 103
			if (HeaderArr[0] === 103) {
				const Release = Subscriptions.get(RequestID);

				if (Release) {
					Subscriptions.delete(RequestID);

					Release();
				}

				return;
			}

			// RequestType.Promise = 100
			if (HeaderArr[0] !== 100) return;

			Probe.Calls.push(`${ChannelName}:${MethodName}`);

			if (Probe.Calls.length > 50) {
				Probe.Calls.shift();
			}

			const Respond = (Result: unknown): void => {
				Port.postMessage(
					BuildIPCMessage(
						[201, RequestID],

						ShapeBinaryResult(MethodName, Result),
					),
				);
			};

			const Fail = (RawCause: unknown): void => {
				const Cause =
					RawCause instanceof Error ? RawCause : String(RawCause);

				Port.postMessage(
					BuildIPCMessage(
						[202, RequestID],

						{
							message:
								Cause instanceof Error ? Cause.message : Cause,

							name: Cause instanceof Error ? Cause.name : "Error",
						},
					),
				);
			};

			const TauriCommand = MapChannelMethodToTauri(
				ChannelName,

				MethodName,
			);

			// No route: answer an honest PromiseError naming the channel and
			// method instead of a silent `null` success. Stubs carry no
			// shared-process methods.
			if (TauriCommand === null) {
				Fail(
					new Error(
						`No handler for shared-process IPC channel '${ChannelName}' method '${MethodName}'`,
					),
				);

				return;
			}

			InvokeMountainRaw(
				TauriCommand,

				CoerceTauriParameters(
					ChannelName,

					MethodName,

					Body,
				),
			)
				.then((Result) => {
					RecordWatchHandle(Body, Result);

					Respond(Result);
				})
				.catch(Fail);
		} catch {}
	};

	// Announce the channel server: VS Code's `ChannelClient` stays
	// `Uninitialized` and queues every request until it receives the
	// `ResponseType.Initialize` (200) frame from the server side of the port.
	Port.postMessage(BuildIPCMessage([200], undefined));

	Port.start();
};
