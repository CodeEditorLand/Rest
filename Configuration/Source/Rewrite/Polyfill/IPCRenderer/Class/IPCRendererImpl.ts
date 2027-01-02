/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Class/IPCRendererImpl.ts: IPC renderer class implementing Electron's `ipcRenderer` with a built-in binary IPC loopback.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Class/IPCRendererImpl
 */

import { MarkFileSystemError } from "@codeeditorland/wind/Target/IPC/FileSystemError.js";

import { LocalFileSystemChannel } from "@codeeditorland/wind/Target/Service/Generated/IPCStat.js";

import {
	Invoke as InvokeTauri,
	TauriEventListen,
} from "../../Tauri.js";

import BuildIPCMessage from "../Function/Codec/BuildIPCMessage.js";

import ParseIPCMessage from "../Function/Codec/ParseIPCMessage.js";

import ShapeBinaryResult from "../Function/Codec/ShapeBinaryResult.js";

import ResolveChannelEvent from "../Function/ChannelEvent/ResolveChannelEvent.js";

import SubscribeChannelEvent from "../Function/ChannelEvent/SubscribeChannelEvent.js";

import SubscribeWire from "../Function/ChannelEvent/SubscribeWire.js";

import CoerceTauriParameters from "../Function/Routing/CoerceTauriParameters.js";

import InvokeMountainRaw from "../Function/Routing/InvokeMountainRaw.js";

import MapChannelMethodToTauri from "../Function/Routing/MapChannelMethodToTauri.js";

import ServeSharedProcessPort from "../Function/SharedProcess/ServeSharedProcessPort.js";

import RecordWatchHandle from "../Function/Watch/RecordWatchHandle.js";

import type IPCRenderer from "../Interface/IPCRenderer.js";

import type IPCRendererEvent from "../Interface/IPCRendererEvent.js";

import type SendToRequest from "../Interface/SendToRequest.js";

import type ReplyHandler from "../Type/ReplyHandler.js";

import FileSystemWirePrefix from "../Value/FileSystemWirePrefix.js";

import InternalVSCodeChannels from "../Value/InternalVSCodeChannels.js";

import ServedSharedProcessNonces from "../Value/ServedSharedProcessNonces.js";

import VSCodeEventWires from "../Value/VSCodeEventWires.js";

import VSCodeSendCommands from "../Value/VSCodeSendCommands.js";

/**
 * IPC Renderer class that implements Electron's ipcRenderer API
 * with a built-in binary IPC loopback that speaks VS Code's ChannelClient protocol.
 */
export default class Class implements IPCRenderer {
	/** Event listeners by channel. */
	listeners = new Map<
		string,
		Set<(event: IPCRendererEvent, ...args: unknown[]) => void>
	>();

	/** Pending `sendTo` requests by request id. */
	replyHandlers = new Map<number, SendToRequest>();

	/** Next request id for `sendTo`. */
	replyCounter = 0;

	/** Once listeners by channel, held weakly. */
	onceListeners = new Map<
		string,
		Set<WeakRef<(event: IPCRendererEvent, ...args: unknown[]) => void>>
	>();

	/** Once-listener wrappers by channel: original listener to registered wrapper. */
	onceWrappers = new Map<string, Map<unknown, unknown>>();

	/** Binary-IPC event subscriptions: EventListen request id to its release. */
	eventSubscriptions = new Map<number, () => void>();

	/** Binary-IPC request ids cancelled by PromiseCancel (101) before reply. */
	cancelledRequests = new Set<number>();

	/** Pending utilityProcessWorker `createWorker` request ids by window id. */
	pendingWorkerCreates = new Map<number, number[]>();

	/** Tauri event subscriptions registered by `on`: channel to listener to release. */
	tauriSubscriptions = new Map<string, Map<unknown, () => void>>();

	/** Build the Electron-shaped event object passed to `ipcRenderer` listeners. */
	private createEvent(): IPCRendererEvent {
		return {
			ports: [],

			sender: {
				send: (Channel: string, ...Args: unknown[]) => {
					this.send(Channel, ...Args);
				},
			},

			senderId: 0,

			senderIsMainFrame: true,
		};
	}

	/**
	 * Emit one payload to every listener registered on `<Channel>`.
	 */
	private emitChannel(Channel: string, Payload: unknown): void {
		const Listeners = this.listeners.get(Channel);

		if (!Listeners) return;

		for (const Listener of Array.from(Listeners)) {
			try {
				Listener(this.createEvent(), Payload);
			} catch (Error) {}
		}
	}

	/**
	 * Emit a vscode:message event to registered listeners (loopback)
	 */
	private emitMessage(Data: Uint8Array | ArrayBuffer): void {
		this.emitChannel("vscode:message", Data);
	}

	/**
	 * Handle the VS Code binary IPC protocol (loopback responder).
	 * Parses incoming binary requests and answers them over `vscode:message`.
	 *
	 * - `Promise` (100): routable channel → `MountainIPCInvoke`; otherwise the
	 *   sync stub table. Response is `PromiseSuccess` (201) / `PromiseError`
	 *   (202).
	 * - `EventListen` (102): `localFilesystem.readFileStream` is answered by
	 *   reading once via `file:readFile` and emitting the data frame + `"end"`
	 *   (`streamFileRead`); other channel events subscribe to the Tauri wire
	 *   (`ChannelEventBridge`) and emit `EventFire` (204) per payload.
	 * - `EventDispose` (103): release the subscription.
	 * - `PromiseCancel` (101): marks the request id cancelled; the late
	 *   PromiseSuccess/PromiseError frame is not emitted.
	 */
	private async handleBinaryIPC(Buffer: ArrayBuffer): Promise<void> {
		try {
			const { Header, Body } = ParseIPCMessage(Buffer);

			const HeaderArr = Header as number[];

			if (!Array.isArray(HeaderArr)) return;

			const Type = HeaderArr[0];

			// RequestType.Promise = 100
			if (Type === 100) {
				const RequestID = Number(HeaderArr[1] ?? 0);

				this.cancelledRequests.delete(RequestID);

				const ChannelName = String(HeaderArr[2] ?? "");

				const MethodName = String(HeaderArr[3] ?? "");

				// Utility-process worker lifecycle: there is no child utility process
				// in Tauri, so the port loopback serves the worker channel and the
				// `createWorker` promise resolves to a normal termination only when
				// the workbench disposes that worker. Resolving it immediately would
				// make the stock consumer reset the worker before its first call.
				if (
					ChannelName === "utilityProcessWorker" &&
					MethodName === "createWorker"
				) {
					const WindowID = Number(
						(Body as { reply?: { windowId?: unknown } } | undefined)
							?.reply?.windowId ?? 0,
					);

					const Pending =
						this.pendingWorkerCreates.get(WindowID) ?? [];

					Pending.push(RequestID);

					this.pendingWorkerCreates.set(WindowID, Pending);

					return;
				}

				if (
					ChannelName === "utilityProcessWorker" &&
					MethodName === "disposeWorker"
				) {
					const WindowID = Number(
						(Body as { reply?: { windowId?: unknown } } | undefined)
							?.reply?.windowId ?? 0,
					);

					const Pending =
						this.pendingWorkerCreates.get(WindowID) ?? [];

					this.pendingWorkerCreates.delete(WindowID);

					for (const PendingID of Pending) {
						this.emitMessage(
							BuildIPCMessage([201, PendingID], {
								reason: { code: 0 },
							}),
						);
					}
				}

				const TauriCommand = MapChannelMethodToTauri(
					ChannelName,

					MethodName,
				);

				if (TauriCommand !== null) {
					// Routable channel: forward to Mountain via Tauri and
					// relay the real response through the binary IPC.
					const TauriParameters = CoerceTauriParameters(
						ChannelName,

						MethodName,

						Body,
					);

					InvokeMountainRaw(TauriCommand, TauriParameters)
						.then((Result) => {
							if (this.cancelledRequests.delete(RequestID)) {
								return;
							}

							RecordWatchHandle(Body, Result);

							this.emitMessage(
								BuildIPCMessage(
									[201, RequestID],

									ShapeBinaryResult(MethodName, Result),
								),
							);
						})
						.catch((RawCause) => {
							if (this.cancelledRequests.delete(RequestID)) {
								return;
							}

							// Filesystem channel errors must carry the VS Code
							// `FileSystemProviderError` token name so `mkdirp`
							// / `validateWriteFile` recognise a missing path;
							// one classifier owns the mapping.
							const Cause =
								TauriCommand.startsWith(FileSystemWirePrefix) ||
								ChannelName === LocalFileSystemChannel
									? MarkFileSystemError(RawCause)
									: RawCause;

							// `ChannelClient` reads `data.message` / `data.name` /
							// `data.stack` off a PromiseError response; a bare
							// string yields `Error("undefined")`.
							const Response = BuildIPCMessage(
								[202, RequestID],

								{
									message:
										Cause instanceof Error
											? Cause.message
											: String(Cause),

									name:
										Cause instanceof Error
											? Cause.name
											: "Error",

									stack:
										Cause instanceof Error && Cause.stack
											? Cause.stack.split("\n")
											: undefined,
								},
							);

							this.emitMessage(Response);
						});

					return;
				}

				const StubResponse = this.getStubResponse(
					ChannelName,

					MethodName,

					Body,
				);

				// Check for error sentinel - send PromiseError (202) instead
				if (
					typeof StubResponse === "string" &&
					StubResponse.startsWith("__IPC_ERROR__")
				) {
					// PromiseError format: [202, requestId], { message, name }
					const Response = BuildIPCMessage(
						[202, RequestID],

						{ message: StubResponse.slice(13), name: "Error" },
					);

					setTimeout(() => this.emitMessage(Response), 0);
				} else {
					// PromiseSuccess (201) + stub data
					const Response = BuildIPCMessage(
						[201, RequestID],

						StubResponse,
					);

					setTimeout(() => this.emitMessage(Response), 0);
				}
			}

			// RequestType.EventListen = 102
			else if (Type === 102) {
				const RequestID = Number(HeaderArr[1] ?? 0);

				const ChannelName = String(HeaderArr[2] ?? "");

				const EventName = String(HeaderArr[3] ?? "");

				// `DiskFileSystemProviderClient.readFileStream` listens on
				// `localFilesystem.readFileStream` (a pull stream delivered as
				// EventFire 204 data frames ending in "end"). There is no
				// ChannelEventBridge entry for it, so answer it by reading the
				// file once via `file:readFile` and emitting data + "end";
				// without this the editor stays in infinite progress (no read
				// IPC is ever issued).
				if (
					ChannelName === LocalFileSystemChannel &&
					EventName === "readFileStream"
				) {
					this.streamFileRead(RequestID, ChannelName, Body);

					return;
				}

				await this.subscribeBinaryEvent(
					RequestID,

					ChannelName,

					EventName,

					Body,
				);
			}

			// RequestType.EventDispose = 103
			else if (Type === 103) {
				const RequestID = Number(HeaderArr[1] ?? 0);

				const Release = this.eventSubscriptions.get(RequestID);

				if (Release) {
					this.eventSubscriptions.delete(RequestID);

					Release();
				}
			}

			// RequestType.PromiseCancel = 101 - the client dropped its handler;
			// mark the request so a late response frame is not emitted.
			else if (Type === 101) {
				this.cancelledRequests.add(Number(HeaderArr[1] ?? 0));

				const CancelledID = Number(HeaderArr[1] ?? 0);

				for (const [WindowID, Pending] of this.pendingWorkerCreates) {
					const At = Pending.indexOf(CancelledID);

					if (At >= 0) {
						Pending.splice(At, 1);

						if (Pending.length === 0)
							this.pendingWorkerCreates.delete(WindowID);

						break;
					}
				}
			}
		} catch (Error) {}
	}

	/**
	 * Answer a binary-IPC `EventListen` on `localFilesystem.readFileStream`:
	 * read the file through `file:readFile`, emit one EventFire (204) data
	 * frame shaped as a VSBuffer, then emit `"end"`; on failure emit an error
	 * object so the stream errors instead of hanging.
	 */
	private streamFileRead(
		RequestID: number,

		ChannelName: string,

		Body: unknown,
	): void {
		const Emit = (Payload: unknown): void => {
			this.emitMessage(BuildIPCMessage([204, RequestID], Payload));
		};

		const Command = MapChannelMethodToTauri(ChannelName, "readFile");

		if (Command === null) {
			Emit({ message: "readFileStream has no route", name: "Error" });

			return;
		}

		InvokeMountainRaw(
			Command,

			CoerceTauriParameters(ChannelName, "readFile", Body),
		)
			.then((Result) => {
				Emit(ShapeBinaryResult("readFile", Result));

				Emit("end");
			})
			.catch((RawCause) => {
				const Cause = MarkFileSystemError(RawCause);

				Emit({
					message:
						Cause instanceof Error ? Cause.message : String(Cause),
					name: "Error",
				});
			});
	}

	/**
	 * Subscribe a binary-IPC `EventListen` request to its Tauri event wire.
	 *
	 * The channel-event table is `ChannelEventBridge` (Wind's
	 * `IPC/ChannelEvent.ts`), the same table `TauriMainProcessService` reads.
	 * A channel event with no entry has no wire and never fires.
	 */
	private async subscribeBinaryEvent(
		RequestID: number,

		ChannelName: string,

		EventName: string,

		Argument?: unknown,
	): Promise<void> {
		if (!ResolveChannelEvent(ChannelName, EventName)) return;

		const Release = await SubscribeChannelEvent(
			ChannelName,

			EventName,

			(Payload) => {
				this.emitMessage(BuildIPCMessage([204, RequestID], Payload));
			},

			Argument,
		);

		this.eventSubscriptions.set(RequestID, Release);
	}

	/**
	 * Refuse a channel method call that has no Mountain route.
	 *
	 * Every unhandled channel/method returns the `__IPC_ERROR__` sentinel; the
	 * caller answers PromiseError (202) naming the channel and method rather than
	 * a synthetic success. The inert stub table was removed after its burn-down.
	 */
	private getStubResponse(
		Channel: string,

		Method: string,

		_Args: unknown,
	): unknown {
		return `__IPC_ERROR__No handler for IPC channel '${Channel}' method '${Method}'`;
	}

	/**
	 * Send a message on `<channel>`: answer `vscode:hello`, handle binary IPC on
	 * `vscode:message`, serve the shared-process port handshake, forward the
	 * known `vscode:*` host commands to their real `nativeHost:*` handlers,
	 * drop the remaining `vscode:*` channels, and fire-and-forget a
	 * `prefix:method` channel to `MountainIPCInvoke`.
	 */
	send(channel: string, ...args: unknown[]): void {
		// Handle VS Code binary IPC protocol
		// `vscode:*` control channels are Electron / VS Code binary-IPC protocol
		// names, absent from Wind's Channel registry; the binary-IPC loopback
		// serves the ones the workbench actually sends.
		// Shared-process MessagePort handshake (acquirePort): `acquire` ran
		// first (wrapped in `installIPCRendererShim`) and already posted the
		// port for this nonce; if not, create and serve it here.
		if (channel === "vscode:createSharedProcessChannelConnection") {
			const Nonce = String(args[0] ?? "");

			if (!ServedSharedProcessNonces.has(Nonce)) {
				ServedSharedProcessNonces.add(Nonce);

				const { port1, port2 } = new MessageChannel();

				ServeSharedProcessPort(port1);

				window.postMessage(Nonce, "*", [port2]);
			}

			return;
		}

		if (channel === "vscode:hello") {
			// The ChannelClient waits for Initialize (type 200) response.
			// Send it asynchronously so the listener is registered first.
			setTimeout(() => {
				this.emitMessage(BuildIPCMessage([200], undefined));
			}, 0);

			return;
		}

		if (channel === "vscode:message") {
			// Binary IPC message from workbench → parse and respond
			const Buffer = args[0];

			if (Buffer instanceof ArrayBuffer || ArrayBuffer.isView(Buffer)) {
				// Electron's `send` is synchronous: the binary loopback runs
				// its lazy subscription outside the returned value.
				void this.handleBinaryIPC(
					Buffer instanceof ArrayBuffer
						? Buffer
						: (Buffer.buffer.slice(
								Buffer.byteOffset,

								Buffer.byteOffset + Buffer.byteLength,
							) as ArrayBuffer),
				);
			}

			return;
		}

		// Electron `vscode:*` control channels that map onto a real Mountain
		// handler. The rest of the namespace has no host command and is dropped.
		const HostCommand = VSCodeSendCommands[channel];

		if (HostCommand !== undefined) {
			void InvokeMountainRaw(HostCommand, []).catch((Error: unknown) => {
				(globalThis as any).__LAND_POLYFILL_TELEMETRY__?.On(
					"ipc.fire-and-forget",

					Error,

					{ Command: HostCommand },
				);
			});

			return;
		}

		// Known no-op channels - drop (no Tauri command exists). Every other
		// Electron `vscode:*` control channel is in this family, so the
		// namespace predicate is the whole rule.
		if (channel.startsWith("vscode:")) {
			return;
		}

		// Direct Electron-style send: a `prefix:method` channel is already a
		// Mountain wire; fire-and-forget. A channel without a wire has no
		// route and is dropped.
		if (channel.includes(":")) {
			void InvokeMountainRaw(channel, args).catch((Error: unknown) => {
				(globalThis as any).__LAND_POLYFILL_TELEMETRY__?.On(
					"ipc.fire-and-forget",

					Error,

					{ Command: channel },
				);
			});
		}
	}

	/**
	 * Synchronous send is not supported; always returns `undefined`.
	 */
	sendSync(_channel: string, ..._args: unknown[]): unknown {
		return undefined;
	}

	/**
	 * Invoke main process and get response
	 */
	async invoke<T = unknown>(channel: string, ...args: unknown[]): Promise<T> {
		// `vscode:fetchShellEnv` is the sandbox preload's shell-environment
		// request; Mountain exposes the same data as the direct
		// `process_get_shell_env` command.
		if (channel === "vscode:fetchShellEnv") {
			return await InvokeTauri<T>("process_get_shell_env", {});
		}

		// The workbench reports a custom zoom level after the user zooms;
		// Mountain's `window:setZoom` applies it to the main webview and records
		// it in the window state. `undefined` means the configured level equals
		// the current one, so only a finite number is forwarded.
		if (channel === "vscode:notifyZoomLevel") {
			const Level = args[0];

			if (typeof Level === "number" && Number.isFinite(Level)) {
				return await InvokeMountainRaw<T>("window:setZoom", [Level]);
			}

			return undefined as T;
		}

		// Other Electron control channels have no Mountain route.
		if (channel.startsWith("vscode:")) return undefined as T;

		// Direct Electron-style invoke: a `prefix:method` channel is already a
		// Mountain wire; a channel without a wire has no route.
		if (!channel.includes(":")) return undefined as T;

		return await InvokeMountainRaw<T>(channel, args);
	}

	/**
	 * Register event listener
	 */
	on(
		channel: string,

		listener: (event: IPCRendererEvent, ...args: unknown[]) => void,
	): this {
		if (!this.listeners.has(channel)) {
			this.listeners.set(channel, new Set());
		}

		const ChannelListeners = this.listeners.get(channel)!;

		if (ChannelListeners.has(listener)) return this;

		ChannelListeners.add(listener);

		// Also register with Tauri for main→renderer communication
		this.registerTauriListener(channel, listener);

		return this;
	}

	/**
	 * Register one-time event listener
	 */
	once(
		channel: string,

		listener: (event: IPCRendererEvent, ...args: unknown[]) => void,
	): this {
		if (!this.onceListeners.has(channel)) {
			this.onceListeners.set(channel, new Set());
		}

		this.onceListeners.get(channel)!.add(new WeakRef(listener));

		// Create wrapper that removes listener after first call
		const wrappedListener = (
			_event: IPCRendererEvent,
			...args: unknown[]
		) => {
			const Wrappers = this.onceWrappers.get(channel);

			if (Wrappers) {
				for (const [Original, Wrapped] of Wrappers) {
					if (Wrapped === wrappedListener) {
						Wrappers.delete(Original);
					}
				}
			}

			this.removeListener(channel, wrappedListener);

			listener(_event, ...args);
		};

		let Wrappers = this.onceWrappers.get(channel);

		if (!Wrappers) {
			Wrappers = new Map();

			this.onceWrappers.set(channel, Wrappers);
		}

		Wrappers.set(listener, wrappedListener);

		this.on(channel, wrappedListener);

		return this;
	}

	/**
	 * Remove specific listener
	 */
	removeListener(
		channel: string,

		listener: (event: IPCRendererEvent, ...args: unknown[]) => void,
	): this {
		const channelListeners = this.listeners.get(channel);

		let Target = listener;

		if (channelListeners && !channelListeners.has(listener)) {
			const Wrappers = this.onceWrappers.get(channel);

			const Wrapped = Wrappers?.get(listener);

			if (typeof Wrapped === "function") {
				Target = Wrapped as typeof listener;

				Wrappers?.delete(listener);
			}
		}

		if (channelListeners?.delete(Target)) {
			this.releaseTauriSubscription(channel, Target);

			if (channelListeners.size === 0) {
				this.listeners.delete(channel);
			}
		}

		return this;
	}

	/**
	 * Remove all listeners for a channel
	 */
	removeAllListeners(channel?: string): this {
		const Clear = (Name: string): void => {
			this.listeners.delete(Name);

			const Wrappers = this.onceWrappers.get(Name);

			if (Wrappers) {
				for (const Wrapped of Wrappers.values()) {
					if (typeof Wrapped === "function") {
						this.releaseTauriSubscription(Name, Wrapped);
					}
				}

				Wrappers.clear();

				this.onceWrappers.delete(Name);
			}

			const Subscriptions = this.tauriSubscriptions.get(Name);

			if (Subscriptions) {
				for (const Release of Subscriptions.values()) Release();

				Subscriptions.clear();

				this.tauriSubscriptions.delete(Name);
			}
		};

		if (channel) {
			Clear(channel);
		} else {
			for (const Name of new Set([
				...this.listeners.keys(),
				...this.tauriSubscriptions.keys(),
				...this.onceWrappers.keys(),
			])) {
				Clear(Name);
			}
		}

		return this;
	}

	/**
	 * Client-side request-reply pattern (sendTo + onReply)
	 */
	sendTo(channel: string, args: unknown[], callback: ReplyHandler): void {
		const requestID = ++this.replyCounter;

		this.replyHandlers.set(requestID, {
			args,

			callback,

			channel,

			timestamp: Date.now(),
		} satisfies SendToRequest);

		this.invoke(channel, ...args)
			.then((response) => {
				const handler = this.replyHandlers.get(requestID);

				if (handler) {
					handler.callback(response);

					this.replyHandlers.delete(requestID);
				}
			})
			.catch((error) => {
				const handler = this.replyHandlers.get(requestID);

				if (handler) {
					handler.callback({ error: error.message });

					this.replyHandlers.delete(requestID);
				}
			});
	}

	/**
	 * Register reply handler for sendTo pattern
	 */
	onReply(channel: string, handler: ReplyHandler): void {
		this.on(channel, (_event, ...args) => {
			handler(args[0]);
		});
	}

	/** Track one Tauri subscription so removal releases it. */
	private trackTauriSubscription(
		Channel: string,

		Listener: unknown,

		Release: () => void,
	): void {
		let Subscriptions = this.tauriSubscriptions.get(Channel);

		if (!Subscriptions) {
			Subscriptions = new Map();

			this.tauriSubscriptions.set(Channel, Subscriptions);
		}

		Subscriptions.set(Listener, Release);
	}

	/** Release one listener's Tauri subscription, when it has one. */
	private releaseTauriSubscription(Channel: string, Listener: unknown): void {
		const Subscriptions = this.tauriSubscriptions.get(Channel);

		const Release = Subscriptions?.get(Listener);

		if (!Release) return;

		Subscriptions!.delete(Listener);

		if (Subscriptions!.size === 0) {
			this.tauriSubscriptions.delete(Channel);
		}

		Release();
	}

	/**
	 * Register the Tauri event listener for one Electron `ipcRenderer.on`
	 * channel. The internal `vscode:*` control channels are served by the
	 * binary-IPC loopback and never subscribed; `vscode:runAction` and
	 * `vscode:showInfoMessage` use their `sky://` wires, and every other
	 * channel listens on the Tauri event of the same name.
	 */
	private registerTauriListener(
		Channel: string,

		Listener: (event: IPCRendererEvent, ...args: unknown[]) => void,
	): void {
		if (InternalVSCodeChannels.has(Channel)) return;

		if (Channel === "vscode:runAction") {
			this.registerRunActionListener(Listener);

			return;
		}

		const Release = SubscribeWire(
			VSCodeEventWires[Channel] ?? { Channel },

			(Payload) => {
				this.emitChannel(Channel, Payload);
			},
		);

		this.trackTauriSubscription(Channel, Listener, Release);
	}

	/**
	 * Bridge fire-and-forget `sky://command/execute` payloads to the
	 * workbench's `vscode:runAction` listener. Round-trip payloads
	 * (`RequestIdentifier`) are owned by Sky's `InstallCommands` bridge, which
	 * executes the command once and answers Mountain with the real result;
	 * this listener leaves them untouched so they never execute twice.
	 */
	private registerRunActionListener(
		Listener: (event: IPCRendererEvent, ...args: unknown[]) => void,
	): void {
		const Wire = VSCodeEventWires["vscode:runAction"]!;

		let Disposed = false;

		let Unlisten: (() => void) | null = null;

		void TauriEventListen(Wire.Channel, (RawPayload) => {
			if (Disposed) return;

			const Obj = RawPayload as
				{ RequestIdentifier?: unknown } | null | undefined;

			// Sky's `InstallCommands` bridge owns every round-trip command
			// request: it runs the command through the workbench command
			// service and resolves Mountain's pending request with the real
			// serialized result. Executing it here as well would run the
			// command twice and race the reply, so only fire-and-forget
			// payloads go through the upstream `vscode:runAction` listener.
			if (
				typeof Obj?.RequestIdentifier === "string" &&
				Obj.RequestIdentifier.length > 0
					? Obj.RequestIdentifier
					: undefined
			)
				return;

			const Mapped = Wire.Map ? Wire.Map(RawPayload) : RawPayload;

			if (Mapped === undefined) return;

			try {
				(
					Listener as (
						Event: IPCRendererEvent,
						...Args: unknown[]
					) => unknown
				)(this.createEvent(), Mapped);
			} catch (Error) {
				console.error(
					"[IPCRenderer] vscode:runAction listener failed",

					Error,
				);
			}
		})
			.then((Release) => {
				if (Disposed) {
					Release();

					return;
				}

				Unlisten = Release;
			})
			.catch(() => {});

		this.trackTauriSubscription("vscode:runAction", Listener, () => {
			Disposed = true;

			Unlisten?.();

			Unlisten = null;
		});
	}

	/**
	 * Cleanup method to remove all listeners
	 */
	cleanup(): void {
		this.removeAllListeners();

		this.onceListeners.clear();

		this.replyHandlers.clear();

		for (const Release of this.eventSubscriptions.values()) Release();

		this.eventSubscriptions.clear();
	}
}