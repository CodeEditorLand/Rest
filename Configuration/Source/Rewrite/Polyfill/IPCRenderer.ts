/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer.ts: polyfill for Electron's `ipcRenderer` with a VS Code binary-IPC loopback.
 *
 * @module IPCRendererShim
 *
 * ## Contract
 *
 * - `getIPCRenderer() -> IPCRenderer`: returns the single `IPCRendererImpl` instance, creating it on first call.
 * - `installIPCRendererShim()`: claims `__IPC_RENDERER_SHIM_INSTALLED__`, sets `window.vscode.ipcRenderer` when `window.vscode` exists, and always sets `window.__IPC_RENDERER__`; a second call is a no-op.
 * - `send(<Channel>, ...<Args>)`: `vscode:hello` answers with Initialize (200); `vscode:message` parses an `ArrayBuffer` or view as binary IPC; any other `vscode:*` channel is dropped; a `prefix:method` channel is forwarded fire-and-forget to `MountainIPCInvoke`.
 * - `invoke(<Channel>, ...<Args>) -> Promise<T>`: calls `MountainIPCInvoke` for a `prefix:method` channel; any other channel resolves `undefined`.
 * - `sendSync(<Channel>, ...<Args>) -> undefined`: not synchronous; always returns `undefined`.
 * - Binary IPC loopback: a `(channel, method)` pair is routed through `ResolveRoute` to `<prefix>:<method>` and invoked with positional params, answering PromiseSuccess (201) / PromiseError (202); a pair with no route falls back to `StubChannels`, and with the stub table now empty (`StubRows = []`) an absent stub answers PromiseError (202) naming the channel and method instead of a synthetic success; EventListen (102) subscribes to `ChannelEventBridge` and emits EventFire (204); EventDispose (103) releases the subscription; PromiseCancel (101) is ignored.
 * - Refuses to route a channel with no prefix: returns `undefined` or a stub instead of calling an unknown Mountain command (mechanism: the `ResolveRoute` `null` result and the `channel.includes(":")` test).
 * - MUST serialize a Mountain `readFile`/`read` result as a VSBuffer (protocol type 3), and an fd `read` result as `[VSBuffer, bytesRead]`.
 *
 * ## Limits
 *
 * - `registerTauriListener` is a no-op; main-to-renderer events arrive only through the binary-IPC event path.
 * - `on` listeners are kept in memory; `cleanup()` clears them and releases every event subscription.
 * - A stub response is emitted on a zero-delay timer, and a throwing listener is swallowed.
 */

// ============================================================================
// Imports
// ============================================================================

import { ChannelEventBridge } from "@codeeditorland/wind/Target/IPC/ChannelEvent.js";
import { ResolveRoute } from "@codeeditorland/wind/Target/IPC/ChannelRoute.js";
import { StubChannels } from "@codeeditorland/wind/Target/IPC/ChannelStub.js";
import { MarkFileSystemError } from "@codeeditorland/wind/Target/IPC/FileSystemError.js";
import {
	LocalFileSystemChannel,
	LocalFileSystemRoute,
} from "@codeeditorland/wind/Target/Service/Generated/IPCStat.js";

import { Claim } from "./Claim.js";
import { InvokeMountain } from "./Tauri.js";

/** Filesystem wire prefix (`file:`), derived from Wind's generated route. */
const FileSystemWirePrefix = `${LocalFileSystemRoute[LocalFileSystemChannel]}:`;

/** The event object an `ipcRenderer` listener receives. */
interface IPCRendererEvent {
	/** Send a message back on `<Channel>`. */
	sender: { send: (Channel: string, ...Args: unknown[]) => void };

	/** Numeric id of the sender. */
	senderId: number;

	/** Whether the sender is the main frame. */
	senderIsMainFrame: boolean;

	/** Message ports carried by the event. */
	ports: unknown[];
}

/** The subset of Electron's `ipcRenderer` this shim provides. */
interface IPCRenderer {
	/** Send a message on `<Channel>`. */
	send(Channel: string, ...Args: unknown[]): void;

	/** Unsupported synchronous send; returns `undefined`. */
	sendSync(_Channel: string, ..._Args: unknown[]): unknown;

	/** Register a listener for `<Channel>`. */
	on(
		Channel: string,

		Listener: (Event: IPCRendererEvent, ...Args: unknown[]) => void,
	): this;

	/** Register a listener that is removed after its first call. */
	once(
		Channel: string,

		Listener: (Event: IPCRendererEvent, ...Args: unknown[]) => void,
	): this;

	/** Remove one listener from `<Channel>`. */
	removeListener(
		Channel: string,

		Listener: (Event: IPCRendererEvent, ...Args: unknown[]) => void,
	): this;

	/** Remove every listener for `<Channel>`, or for all channels when omitted. */
	removeAllListeners(Channel?: string): this;

	/** Invoke `<Channel>` with `<Args>` and pass the reply or `{ error }` to `<Callback>`. */
	sendTo(
		Channel: string,

		Args: unknown[],

		Callback: (Reply: unknown) => void,
	): void;

	/** Register a handler for replies on `<Channel>`. */
	onReply(Channel: string, Handler: (Reply: unknown) => void): void;
}

// ============================================================================
// Types
// ============================================================================

/**
 * Reply handler for client-side request-reply pattern
 */
type ReplyHandler = (response: unknown) => void;

/** SendTo request with callback */
interface SendToRequest {
	/** Channel the request is sent on. */
	channel: string;

	/** Arguments passed to `invoke`. */
	args: unknown[];

	/** Called with the reply, or with `{ error }` when the invoke rejects. */
	callback: ReplyHandler;

	/** When the request was registered. */
	timestamp: number;
}

// ============================================================================
// VS Code Binary IPC Protocol - Loopback Responder
// ============================================================================

/** Encoder shared by `SerializeIPC`. */
const TextEncoderInstance = new TextEncoder();

/** Decoder shared by `ParseIPCMessage`. */
const TextDecoderInstance = new TextDecoder();

/**
 * Serialize one value into VS Code's binary IPC format. Speaks the same
 * protocol as ipc.js ChannelServer/ChannelClient.
 *
 * DataType enum: Undefined=0, String=1, Buffer=2, VSBuffer=3, Array=4, Object=5, Int=6
 * RequestType: Promise=100, PromiseCancel=101, EventListen=102, EventDispose=103
 * ResponseType: Initialize=200, PromiseSuccess=201, PromiseError=202, PromiseErrorObj=203, EventFire=204
 */
function SerializeIPC(Data: unknown): Uint8Array {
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
			const Encoded = TextEncoderInstance.encode(JSON.stringify(Value));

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
}

/**
 * Whether a value is a VSBuffer (or a VSBuffer-shaped wrapper): a byte view
 * with a `byteLength`. `SerializeIPC` writes it as protocol type 3.
 */
function IsVSBuffer(
	Value: unknown,
): Value is { buffer: Uint8Array; byteLength: number } {
	if (typeof Value !== "object" || Value === null) return false;

	const Candidate = Value as { buffer?: unknown; byteLength?: unknown };

	return (
		ArrayBuffer.isView(Candidate.buffer) &&
		typeof Candidate.byteLength === "number"
	);
}

/** A VSBuffer-shaped wrapper over bytes (`SerializeIPC` emits type 3). */
function BufferValue(Bytes: Uint8Array): {
	buffer: Uint8Array;

	byteLength: number;
} {
	return { buffer: Bytes, byteLength: Bytes.byteLength };
}

/** Decode a base64 wire buffer; legacy number arrays stay accepted. */
function DecodeWireBuffer(Value: unknown): Uint8Array | null {
	if (Array.isArray(Value)) return new Uint8Array(Value as number[]);

	if (typeof Value === "string") {
		const Binary = atob(Value);

		const Bytes = new Uint8Array(Binary.length);

		for (let Index = 0; Index < Binary.length; Index++) {
			Bytes[Index] = Binary.charCodeAt(Index);
		}

		return Bytes;
	}

	if (Value instanceof Uint8Array) return Value;

	return null;
}

/**
 * Reshape a Mountain filesystem result into the wire shape VS Code's
 * `DiskFileSystemProviderClient` expects:
 * - `readFile` / `read` returning `{ buffer: string | number[] }` becomes a bare
 *   VSBuffer (protocol type 3);
 * - fd `read` returning `{ buffer, bytesRead }` becomes `[VSBuffer, bytesRead]`.
 */
function ShapeBinaryResult(Method: string, Result: unknown): unknown {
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
}

/**
 * Convert binary values inside one Mountain parameter to the `{buffer:
 * number[]}` shape Mountain's handlers read (`FileWriteNative`): a binary
 * frame parsed off the wire is a `Uint8Array`, which JSON cannot carry as
 * bytes.
 */
function ToTauriValue(Value: unknown): unknown {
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
}

/** Build a complete IPC message: serialize(header) + serialize(body) */
function BuildIPCMessage(Header: unknown, Body: unknown): Uint8Array {
	const H = SerializeIPC(Header);

	const B = SerializeIPC(Body);

	const Result = new Uint8Array(H.length + B.length);

	Result.set(H, 0);

	Result.set(B, H.length);

	return Result;
}

/** Parse an incoming IPC message into header + body */
function ParseIPCMessage(Buffer: ArrayBuffer): {
	Header: unknown;

	Body: unknown;
} {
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

				return JSON.parse(DecodedText);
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
}

// ============================================================================
// Channel → Tauri routing (binary IPC path)
// ============================================================================

/**
 * Map a VS Code ChannelClient `(channel, method)` pair to a Mountain
 * Tauri command name. Returns `null` when the pair should fall through
 * to the sync stub table in `getStubResponse`.
 *
 * The workbench reaches this code path when it invokes `getChannel(X)`
 * on its `MainProcessService` (bundled by VS Code, uses Electron-style
 * binary IPC). Without this routing, filesystem, storage, and
 * configuration ops all resolved to synthetic stubs - the explorer
 * showed nothing, search never left the workbench, and workspace
 * state was not persisted.
 *
 * Route prefixes come from `ResolveRoute` (Wind's `IPC/ChannelRoute.ts`),
 * which derives them from the generated `Channel` registry - the same
 * definition `TauriMainProcessService` uses.
 */
function MapChannelMethodToTauri(
	Channel: string,

	Method: string,
): string | null {
	const Prefix = ResolveRoute(Channel);

	if (!Prefix) {
		return null;
	}

	return `${Prefix}:${Method}`;
}

/**
 * Mountain's `MountainIPCInvoke` expects a positional `Vec<Value>` in
 * the `params` field. VS Code's ChannelClient sends the single `arg`
 * object as the body - wrap it in a one-element array so the Mountain
 * handler receives the argument at index 0. Methods whose handler
 * takes no arguments collapse to `[]`.
 */
function CoerceTauriParameters(
	_Channel: string,

	_Method: string,

	Body: unknown,
): unknown[] {
	if (Body === undefined || Body === null) {
		return [];
	}

	return (Array.isArray(Body) ? Body : [Body]).map(ToTauriValue);
}

/**
 * Direct `MountainIPCInvoke` call with the positional parameter list
 * Mountain's dispatcher expects: `{ method, params: [...] }`. Used by the
 * binary IPC bridge (where VS Code's ChannelClient has already produced the
 * positional argument list) and by the direct `send`/`invoke` channels.
 */
async function InvokeMountainRaw<T>(
	Method: string,

	Parameters: unknown[],
): Promise<T> {
	return await InvokeMountain<T>(Method, Parameters);
}

// ============================================================================
// Shared-process MessagePort loopback
// ============================================================================

/** Nonces whose shared-process MessagePort the polyfill already served. */
const ServedSharedProcessNonces: Set<string> = new Set();

/** Response channel of Electron's shared-process channel-connection handshake. */
const SharedProcessResponseChannel =
	"vscode:createSharedProcessChannelConnectionResult";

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
function ServeSharedProcessPort(Port: MessagePort): void {
	Port.onmessage = (Event: MessageEvent) => {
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

			// RequestType.Promise = 100
			if (HeaderArr[0] !== 100) return;

			const RequestID = Number(HeaderArr[1] ?? 0);

			const ChannelName = String(HeaderArr[2] ?? "");

			const MethodName = String(HeaderArr[3] ?? "");

			Probe.Calls.push(`${ChannelName}:${MethodName}`);

			if (Probe.Calls.length > 50) {
				Probe.Calls.shift();
			}

			const Respond = (Result: unknown): void => {
				const Frame = BuildIPCMessage(
					[201, RequestID],

					ShapeBinaryResult(MethodName, Result),
				);

				Port.postMessage(Frame);
			};

			const Fail = (RawCause: unknown): void => {
				const Cause =
					RawCause instanceof Error ? RawCause : String(RawCause);

				const Frame = BuildIPCMessage(
					[202, RequestID],

					{
						message: Cause instanceof Error ? Cause.message : Cause,

						name: Cause instanceof Error ? Cause.name : "Error",
					},
				);

				Port.postMessage(Frame);
			};

			const TauriCommand = MapChannelMethodToTauri(
				ChannelName,

				MethodName,
			);

			// No route: answer null so the channel client resolves instead of
			// hanging (stubs carry no shared-process methods).
			if (TauriCommand === null) {
				Respond(null);

				return;
			}

			const TauriParameters = CoerceTauriParameters(
				ChannelName,

				MethodName,

				Body,
			);

			InvokeMountainRaw(TauriCommand, TauriParameters)
				.then(Respond)
				.catch(Fail);
		} catch {}
	};

	// Announce the channel server: VS Code's `ChannelClient` stays
	// `Uninitialized` and queues every request until it receives the
	// `ResponseType.Initialize` (200) frame from the server side of the port.
	Port.postMessage(BuildIPCMessage([200], undefined));

	Port.start();
}

// ============================================================================
// IPC Renderer Implementation
// ============================================================================

/**
 * IPC Renderer class that implements Electron's ipcRenderer API
 * with a built-in binary IPC loopback that speaks VS Code's ChannelClient protocol.
 */
class IPCRendererImpl implements IPCRenderer {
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

	/** Binary-IPC event subscriptions: EventListen request id to its release. */
	eventSubscriptions = new Map<number, () => void>();

	/**
	 * Emit a vscode:message event to registered listeners (loopback)
	 */
	private emitMessage(Data: Uint8Array | ArrayBuffer): void {
		const Event: IPCRendererEvent = {
			ports: [],

			sender: {} as IPCRendererEvent["sender"],

			senderId: 0,

			senderIsMainFrame: true,
		};

		// No generated owner yet: `vscode:*` control channels are Electron /
		// VS Code binary-IPC protocol names, absent from Wind's Channel registry.
		const Listeners = this.listeners.get("vscode:message");

		if (Listeners) {
			for (const Listener of Listeners) {
				try {
					Listener(Event, Data);
				} catch (Error) {}
			}
		}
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
	 * - `PromiseCancel` (101): the client drops its handler; nothing to cancel.
	 */
	private handleBinaryIPC(Buffer: ArrayBuffer): void {
		try {
			const { Header, Body } = ParseIPCMessage(Buffer);

			const HeaderArr = Header as number[];

			if (!Array.isArray(HeaderArr)) return;

			const Type = HeaderArr[0];

			// RequestType.Promise = 100
			if (Type === 100) {
				const RequestID = Number(HeaderArr[1] ?? 0);

				const ChannelName = String(HeaderArr[2] ?? "");

				const MethodName = String(HeaderArr[3] ?? "");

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
							this.emitMessage(
								BuildIPCMessage(
									[201, RequestID],

									ShapeBinaryResult(MethodName, Result),
								),
							);
						})
						.catch((RawCause) => {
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

				this.subscribeBinaryEvent(RequestID, ChannelName, EventName);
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

			// RequestType.PromiseCancel = 101 - the client drops its handler
			// and ignores the late response; the loopback keeps no in-flight
			// table to cancel.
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

		const Parameters = CoerceTauriParameters(ChannelName, "readFile", Body);

		InvokeMountainRaw(Command, Parameters)
			.then((Result) => {
				Emit(ShapeBinaryResult("readFile", Result));

				Emit("end");
			})
			.catch((RawCause) => {
				const Cause = MarkFileSystemError(RawCause);

				const Message =
					Cause instanceof Error ? Cause.message : String(Cause);

				Emit({ message: Message, name: "Error" });
			});
	}

	/**
	 * Subscribe a binary-IPC `EventListen` request to its Tauri event wire.
	 *
	 * The channel-event table is `ChannelEventBridge` (Wind's
	 * `IPC/ChannelEvent.ts`), the same table `TauriMainProcessService` reads.
	 * A channel event with no entry has no wire and never fires.
	 */
	private subscribeBinaryEvent(
		RequestID: number,

		ChannelName: string,

		EventName: string,
	): void {
		const Wire = (
			ChannelEventBridge as unknown as Record<
				string,
				Record<
					string,
					{
						Channel: string;

						Map?: (Payload: unknown) => unknown;
					}
				>
			>
		)[ChannelName]?.[EventName];

		if (!Wire) return;

		let Disposed = false;

		let Unlisten: (() => void) | null = null;

		this.eventSubscriptions.set(RequestID, () => {
			Disposed = true;

			Unlisten?.();

			Unlisten = null;
		});

		import("@tauri-apps/api/event")
			.then(({ listen }) => {
				if (Disposed) return;

				return listen(
					Wire.Channel,

					(TauriEvent: { payload: unknown }) => {
						const Mapped = Wire.Map
							? Wire.Map(TauriEvent.payload)
							: TauriEvent.payload;

						if (Mapped === undefined) return;

						this.emitMessage(
							BuildIPCMessage([204, RequestID], Mapped),
						);
					},
				);
			})
			.then((Result) => {
				if (typeof Result !== "function") return;

				if (Disposed) {
					Result();

					return;
				}

				Unlisten = Result;
			})
			.catch(() => {});
	}

	/**
	 * Get a stub response for a channel method call.
	 *
	 * The table is `StubChannels` (Wind's `IPC/ChannelStub.ts`), the same
	 * definition `TauriMainProcessService` reads. The stub table is empty after
	 * the burn-down (`StubRows = []`), so a channel/method absent from the table
	 * returns the `__IPC_ERROR__` sentinel; the caller answers PromiseError (202)
	 * naming the channel and method rather than a synthetic success.
	 */
	private getStubResponse(
		Channel: string,

		Method: string,

		_Args: unknown,
	): unknown {
		const Stubs = (
			StubChannels as unknown as Record<
				string,
				Record<string, unknown> | undefined
			>
		)[Channel];

		if (
			Stubs !== undefined &&
			Object.prototype.hasOwnProperty.call(Stubs, Method)
		) {
			return Stubs[Method];
		}

		return `__IPC_ERROR__No handler for IPC channel '${Channel}' method '${Method}'`;
	}

	/**
	 * Send a message on `<channel>`: answer `vscode:hello`, handle binary IPC on
	 * `vscode:message`, drop other `vscode:*` channels, and fire-and-forget a
	 * `prefix:method` channel to `MountainIPCInvoke`.
	 */
	send(channel: string, ...args: unknown[]): void {
		// Handle VS Code binary IPC protocol
		// No generated owner yet: `vscode:*` control channels are Electron /
		// VS Code binary-IPC protocol names, absent from Wind's Channel registry.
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
				this.handleBinaryIPC(
					Buffer instanceof ArrayBuffer
						? Buffer
						: ((Buffer as Uint8Array).buffer as ArrayBuffer),
				);
			}

			return;
		}

		// Known no-op channels - drop (no Tauri command exists). Every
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

		this.listeners.get(channel)!.add(listener);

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
			listener(_event, ...args);

			this.removeListener(channel, wrappedListener);
		};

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

		if (channelListeners) {
			channelListeners.delete(listener);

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
		if (channel) {
			this.listeners.delete(channel);
		} else {
			this.listeners.clear();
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

	/**
	 * Placeholder: Tauri listener registration is not implemented and does nothing.
	 */
	private registerTauriListener(
		_channel: string,

		_listener: (event: IPCRendererEvent, ...args: unknown[]) => void,
	): void {
		// No-op: main-to-renderer events arrive only through the binary-IPC event path.
	}

	/**
	 * Cleanup method to remove all listeners
	 */
	cleanup(): void {
		this.listeners.clear();

		this.onceListeners.clear();

		this.replyHandlers.clear();

		for (const Release of this.eventSubscriptions.values()) Release();

		this.eventSubscriptions.clear();
	}
}

// ============================================================================
// Singleton Instance
// ============================================================================

let ipcRendererInstance: IPCRendererImpl | null = null;

/**
 * Get or create the IPC renderer singleton
 */
export function getIPCRenderer(): IPCRenderer {
	if (!ipcRendererInstance) {
		ipcRendererInstance = new IPCRendererImpl();
	}

	return ipcRendererInstance;
}

// ============================================================================
// Installation
// ============================================================================

/**
 * Install the IPC renderer into `window.vscode.ipcRenderer` and
 * `window.__IPC_RENDERER__`; a second call is a no-op.
 */
export function installIPCRendererShim(): void {
	if (!Claim("__IPC_RENDERER_SHIM_INSTALLED__")) {
		return;
	}

	// Create IPC renderer instance
	const ipcRenderer = getIPCRenderer();

	// Attach to window.vscode if available
	if (
		typeof (window as unknown as { vscode?: Record<string, unknown> })
			.vscode !== "undefined"
	) {
		(
			window as unknown as { vscode?: { ipcRenderer?: IPCRenderer } }
		).vscode!.ipcRenderer = ipcRenderer;
	}

	// Also make available globally for easier access
	(window as unknown as { __IPC_RENDERER__?: IPCRenderer }).__IPC_RENDERER__ =
		ipcRenderer;

	// Serve the shared-process MessagePort handshake in the preload's
	// `ipcMessagePort.acquire`: Wind's acquire posts a port for every response
	// channel but only serves the extension-host one, leaving the shared
	// process port dead (built-in extensions never load). For the shared
	// process response channel, serve the port end ourselves and post the
	// other end with the nonce.
	const VscodeGlobal = (
		window as unknown as {
			vscode?: {
				ipcMessagePort?: {
					acquire?: (ResponseChannel: string, Nonce: string) => void;
				};
			};
		}
	).vscode;

	const MessagePortApi = VscodeGlobal?.ipcMessagePort;

	if (MessagePortApi && typeof MessagePortApi.acquire === "function") {
		const OriginalAcquire = MessagePortApi.acquire.bind(MessagePortApi);

		MessagePortApi.acquire = (ResponseChannel: string, Nonce: string) => {
			if (ResponseChannel === SharedProcessResponseChannel) {
				ServedSharedProcessNonces.add(Nonce);

				const { port1, port2 } = new MessageChannel();

				ServeSharedProcessPort(port1);

				window.postMessage(Nonce, "*", [port2]);

				return;
			}

			return OriginalAcquire(ResponseChannel, Nonce);
		};
	}
}

// ============================================================================
// Exports
// ============================================================================

/** The renderer implementation, exported for tests and embedding. */
export { IPCRendererImpl as IPCRendererClass };

/** The binary IPC codec, exported for tests and embedding. */
export { BuildIPCMessage, ParseIPCMessage, SerializeIPC };

// Auto-install on import
if (typeof window !== "undefined") {
	installIPCRendererShim();
}
