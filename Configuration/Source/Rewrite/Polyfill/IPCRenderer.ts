/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer.ts: polyfill for Electron's `ipcRenderer` with a VS Code binary-IPC loopback.
 *
 * @module IPCRendererShim
 *
 * ## Contract
 *
 * - `getIPCRenderer() -> IPCRenderer`: returns the single `IPCRendererImpl` instance, creating it on first call.
 * - `installIPCRendererShim()`: claims `__IPC_RENDERER_SHIM_INSTALLED__`, sets `window.vscode.ipcRenderer` when `window.vscode` exists, and always sets `window.__IPC_RENDERER__`; a second call is a no-op.
 * - `send(<Channel>, ...<Args>)`: `vscode:hello` answers with Initialize (200); `vscode:message` parses an `ArrayBuffer` or view as binary IPC; `vscode:createSharedProcessChannelConnection` serves the shared-process port; `vscode:toggleDevTools`/`vscode:openDevTools`/`vscode:reloadWindow` forward to their real `nativeHost:*` handlers; any other `vscode:*` channel is dropped; a `prefix:method` channel is forwarded fire-and-forget to `MountainIPCInvoke`.
 * - `invoke(<Channel>, ...<Args>) -> Promise<T>`: `vscode:fetchShellEnv` resolves through the direct `process_get_shell_env` command; `vscode:notifyZoomLevel` forwards a finite numeric level to `window:setZoom` (an absent/non-numeric level is a no-op); any other `vscode:*` channel and any channel without `:` resolves `undefined`; a `prefix:method` channel calls `MountainIPCInvoke`.
 * - `sendSync(<Channel>, ...<Args>) -> undefined`: not synchronous; always returns `undefined`.
 * - Binary IPC loopback: a `(channel, method)` pair is routed through `ResolveRoute` to `<prefix>:<method>` and invoked with positional params, answering PromiseSuccess (201) / PromiseError (202); a pair with no route falls back to `StubChannels`, and with the stub table now empty (`StubRows = []`) an absent stub answers PromiseError (202) naming the channel and method instead of a synthetic success; EventListen (102) subscribes to `ChannelEventBridge` plus the local extra event rows (`localFilesystem.fileChange` → `sky://vfs/fileChange` and `localPty.onDidChangeProperty` → `sky://terminal/property-changed`) and emits EventFire (204); EventDispose (103) releases the subscription; PromiseCancel (101) marks the request id cancelled so the late PromiseSuccess/PromiseError frame is dropped instead of emitted.
 * - File-system channel adaptation: `localFilesystem`/`file` `watch` calls pass VS Code's `[sessionId, requestId, resource, options]` through to Mountain's `file:watch` (which returns a session-scoped `<sessionId>:<requestId>` handle for that shape), and the returned watcher handle is remembered per `requestId`; `unwatch([sessionId, requestId])` sends the remembered handle, and `unwatch([handle])` passes the handle through.
 * - `sharedProcessTunnel` has no registry prefix; its `createTunnel`/`startTunnel`/`setAddress`/`setTunnelInUse`/`destroyTunnel` methods map to Mountain's `process:*` tunnel handlers.
 * - `localFilesystem.fileChange` payloads `{ handle, kind, path }` are reshaped to `IFileChange[]` (`{ resource: { scheme: "file", path }, type }`) and filtered by the `EventListen` argument (a sessionId or handle: payload `sessionId` must equal it, payload `handle` must equal it or start with `<token>:`); `localPty.onDidChangeProperty` payloads `{ id, property, value }` are reshaped to `{ id, property: { type, value } }`.
 * - Extension events are reshaped to the workbench's channel shapes: `extensions.onDidInstallExtensions`/`onInstallExtension` read `sky://extensions/installed` and answer `InstallExtensionResult[]`/`InstallExtensionEvent`, while `extensions.onDidUninstallExtension`/`onUninstallExtension` read `sky://extensions/uninstalled` and answer `DidUninstallExtensionEvent`/`UninstallExtensionEvent`.
 * - Refuses to route a channel with no prefix: returns `undefined` or a stub instead of calling an unknown Mountain command (mechanism: the `ResolveRoute` `null` result and the `channel.includes(":")` test).
 * - MUST serialize a Mountain `readFile`/`read` result as a VSBuffer (protocol type 3), and an fd `read` result as `[VSBuffer, bytesRead]`.
 *
 * ## Limits
 *
 * - `on` listeners are also subscribed to Tauri events: `vscode:runAction` reads `sky://command/execute`, `vscode:showInfoMessage` reads `sky://notification/show`, and every other non-control channel reads the Tauri event of the same name. The internal `vscode:message`/`vscode:hello`/shared-process control channels are not subscribed.
 * - A `vscode:runAction` payload carrying `RequestIdentifier` is a round-trip command request owned by Sky's `InstallCommands` bridge (which executes it once and answers Mountain with the real serialized result); Rest's listener ignores it so the command is never executed twice, and executes only fire-and-forget payloads through the workbench's `vscode:runAction` listener.
 * - Event payloads are delivered as one argument (`event.payload`); an array payload is not spread into multiple listener arguments.
 * - `on` listeners are kept in memory; `cleanup()` clears them and releases every event subscription.
 * - A stub response is emitted on a zero-delay timer, and a throwing listener is swallowed.
 */

// ============================================================================
// Imports
// ============================================================================

import ChannelEventBridge from "@codeeditorland/wind/Target/IPC/ChannelEvent.js";

import ResolveRoute from "@codeeditorland/wind/Target/IPC/ChannelRoute.js";

import StubChannels from "@codeeditorland/wind/Target/IPC/ChannelStub.js";

import { MarkFileSystemError } from "@codeeditorland/wind/Target/IPC/FileSystemError.js";

import {
	LocalFileSystemChannel,
	LocalFileSystemRoute,
} from "@codeeditorland/wind/Target/Service/Generated/IPCStat.js";

import { Claim } from "./Claim.js";

import {
	Invoke as InvokeTauri,
	InvokeMountain,
	TauriEventListen,
} from "./Tauri.js";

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

/** Channel/method pairs whose Mountain handler lives under another prefix. */
const ChannelFallbacks: Record<string, Record<string, string>> = {
	sharedProcessTunnel: {
		createTunnel: "process:createTunnel",

		destroyTunnel: "process:destroyTunnel",

		setAddress: "process:setAddress",

		setTunnelInUse: "process:setTunnelInUse",

		startTunnel: "process:startTunnel",
	},
};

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
 * definition `TauriMainProcessService` uses. `ChannelFallbacks` covers the
 * one shared-process channel the registry does not name.
 */
function MapChannelMethodToTauri(
	Channel: string,

	Method: string,
): string | null {
	const Fallback = ChannelFallbacks[Channel]?.[Method];

	if (Fallback !== undefined) return Fallback;

	const Prefix = ResolveRoute(Channel);

	if (!Prefix) {
		return null;
	}

	return `${Prefix}:${Method}`;
}

/** Watcher handles Mountain returned for a VS Code watch request id. */
const WatchHandles: Map<string, string> = new Map();

/** The request id / handle slot of a VS Code file-watch call. */
function WatchRequestKey(Body: unknown): string {
	const Args = Array.isArray(Body) ? Body : [Body];

	if (typeof Args[1] === "string") return Args[1];

	if (typeof Args[0] === "string") return Args[0];

	return "";
}

/** Remember the handle Mountain returned for a VS Code watch request id. */
function RecordWatchHandle(Body: unknown, Result: unknown): void {
	const Key = WatchRequestKey(Body);

	if (!Key) return;

	if (typeof Result === "string" || typeof Result === "number") {
		WatchHandles.set(Key, String(Result));
	}
}

/** Extract the watcher filter token from a channel `listen` argument. */
function WatchFilterToken(Argument: unknown): string | undefined {
	if (typeof Argument === "string" && Argument) return Argument;

	if (typeof Argument === "number") return String(Argument);

	if (Array.isArray(Argument)) {
		return WatchFilterToken(Argument[0]);
	}

	if (Argument && typeof Argument === "object") {
		const Obj = Argument as { handle?: unknown; sessionId?: unknown };

		if (typeof Obj.handle === "string" && Obj.handle) return Obj.handle;

		if (typeof Obj.handle === "number") return String(Obj.handle);

		if (typeof Obj.sessionId === "string" && Obj.sessionId)
			return Obj.sessionId;
	}

	return undefined;
}

/** Whether a file-change payload belongs to the watcher/session `Argument` names. */
function MatchesWatchFilter(
	Payload: { handle?: unknown; sessionId?: unknown },

	Argument: unknown,
): boolean {
	const Token = WatchFilterToken(Argument);

	if (!Token) return true;

	if (
		typeof Payload.sessionId === "string" ||
		typeof Payload.sessionId === "number"
	) {
		return String(Payload.sessionId) === Token;
	}

	const Handle =
		typeof Payload.handle === "string"
			? Payload.handle
			: typeof Payload.handle === "number"
				? String(Payload.handle)
				: undefined;

	if (Handle === undefined) return true;

	return Handle === Token || Handle.startsWith(`${Token}:`);
}

/** Map a `sky://vfs/fileChange` payload to VS Code's `IFileChange[]`. */
function MapFileChanges(Payload: unknown, Argument?: unknown): unknown {
	if (!Payload || typeof Payload !== "object") return undefined;

	const Obj = Payload as {
		changes?: unknown;

		handle?: unknown;

		kind?: unknown;

		path?: unknown;

		sessionId?: unknown;
	};

	if (!MatchesWatchFilter(Obj, Argument)) return undefined;

	if (Array.isArray(Obj.changes)) return Obj.changes;

	if (typeof Obj.path !== "string") return undefined;

	const Kind = typeof Obj.kind === "string" ? Obj.kind.toLowerCase() : "";

	// VS Code's FileChangeType: UPDATED = 0, ADDED = 1, DELETED = 2.
	const Type =
		Kind === "change" || Kind === "updated"
			? 0
			: Kind === "create" || Kind === "created" || Kind === "added"
				? 1
				: Kind === "delete" || Kind === "deleted"
					? 2
					: undefined;

	if (Type === undefined) return undefined;

	let Path = Obj.path.replace(/\\/g, "/");

	if (/^[A-Za-z]:\//.test(Path)) {
		Path = `/${Path}`;
	}

	return [{ resource: { path: Path, scheme: "file" }, type: Type }];
}

/** Numeric Mountain terminal property ids mapped to VS Code's string enum. */
const TerminalPropertyNames: Record<number, string> = {
	0: "cwd",

	2: "title",

	3: "title",

	4: "resolvedShellLaunchConfig",

	5: "shellType",
};

/** Map `sky://terminal/property-changed` to `IPtyService.onDidChangeProperty`. */
function MapProcessProperty(Payload: unknown): unknown {
	if (!Payload || typeof Payload !== "object") return undefined;

	const Obj = Payload as {
		id?: unknown;

		property?: unknown;

		value?: unknown;
	};

	if (typeof Obj.id !== "number") return undefined;

	if (Obj.property && typeof Obj.property === "object") {
		const Property = Obj.property as { type?: unknown; value?: unknown };

		if (typeof Property.type === "string") {
			return {
				id: Obj.id,

				property: { type: Property.type, value: Property.value },
			};
		}

		return undefined;
	}

	if (typeof Obj.property === "number") {
		const Type = TerminalPropertyNames[Obj.property];

		if (!Type) return undefined;

		return { id: Obj.id, property: { type: Type, value: Obj.value } };
	}

	if (typeof Obj.property === "string") {
		return {
			id: Obj.id,

			property: { type: Obj.property, value: Obj.value },
		};
	}

	return undefined;
}

/** Normalize an extension identifier (`string` or `{ id }`) to `{ id }`. */
function ExtensionIdentifier(Value: unknown): { id: string } | undefined {
	if (typeof Value === "string" && Value) return { id: Value };

	if (Value && typeof Value === "object") {
		const ID = (Value as { id?: unknown }).id;

		if (typeof ID === "string" && ID) return { id: ID };
	}

	return undefined;
}

/**
 * The profile `extensions.json` resource the workbench's
 * `ProfileAwareExtensionManagementChannelClient` compares an event's
 * `profileLocation` against. Mountain echoes the `profileLocation` the
 * install/uninstall call carried (the workbench sends the current profile's
 * `extensionsResource`); this fallback matches the default profile
 * (`vscode-userdata:/User/extensions.json`) for callers that send none.
 */
const DefaultProfileExtensionsResource = {
	$mid: 1,

	authority: "",

	fragment: "",

	path: "/User/extensions.json",

	query: "",

	scheme: "vscode-userdata",
};

/**
 * The `profileLocation` a channel event should carry as URI components:
 * Mountain's echoed `profileLocation` when present, else the default profile.
 * `undefined` would make the profile-aware channel client drop the event
 * before `ExtensionsWorkbenchService` ever sees it.
 */
function ProfileLocationOf(Obj: { profileLocation?: unknown }): unknown {
	const Location = Obj.profileLocation;

	return Location && typeof Location === "object"
		? Location
		: DefaultProfileExtensionsResource;
}

/** Map `sky://extensions/installed` to `InstallExtensionEvent`. */
function MapInstallExtensionEvent(Payload: unknown): unknown {
	if (!Payload || typeof Payload !== "object") return undefined;

	const Obj = Payload as {
		identifier?: unknown;

		location?: unknown;

		profileLocation?: unknown;

		version?: unknown;
	};

	const Identifier = ExtensionIdentifier(Obj.identifier);

	if (!Identifier) return undefined;

	return {
		identifier: Identifier,

		profileLocation: ProfileLocationOf(Obj),

		source: typeof Obj.location === "string" ? Obj.location : undefined,

		version: typeof Obj.version === "string" ? Obj.version : undefined,
	};
}

/**
 * Map `sky://extensions/installed` to `readonly InstallExtensionResult[]`.
 *
 * The result MUST carry `local` (the full `ILocalExtension` envelope Mountain
 * installed): `ExtensionsWorkbenchService.onDidInstallExtensions` adds the
 * extension to `installed` only from `event.local`, and its
 * `waitAndGetInstalledExtension` waits for that entry. `profileLocation` MUST
 * be the URI components of the current profile's `extensions.json`, otherwise
 * `ProfileAwareExtensionManagementChannelClient.filterEvent` drops the event
 * and the Extensions view stays empty after a successful install.
 */
function MapInstallExtensionsEvent(Payload: unknown): unknown {
	if (!Payload || typeof Payload !== "object") return undefined;

	const Obj = Payload as {
		identifier?: unknown;

		local?: unknown;

		profileLocation?: unknown;

		version?: unknown;
	};

	const Identifier = ExtensionIdentifier(Obj.identifier);

	if (!Identifier) return undefined;

	const Result: Record<string, unknown> = {
		identifier: Identifier,

		// InstallOperation.Install (VS Code's enum: None=1, Install=2).
		operation: 2,

		profileLocation: ProfileLocationOf(Obj),
	};

	if (Obj.local && typeof Obj.local === "object") Result.local = Obj.local;

	if (typeof Obj.version === "string") Result.version = Obj.version;

	return [Result];
}

/** Map `sky://extensions/uninstalled` to `UninstallExtensionEvent` / `DidUninstallExtensionEvent`. */
function MapUninstallExtensionEvent(Payload: unknown): unknown {
	if (!Payload || typeof Payload !== "object") return undefined;

	const Obj = Payload as {
		identifier?: unknown;

		profileLocation?: unknown;
	};

	const Identifier = ExtensionIdentifier(Obj.identifier);

	if (!Identifier) return undefined;

	return {
		identifier: Identifier,

		profileLocation: ProfileLocationOf(Obj),
	};
}

/** One channel event wire: a Tauri event name and an optional payload reshaper. */
interface ChannelEventWire {
	/** Tauri event name. */
	Channel: string;

	/** Optional payload reshaper; `undefined` means the payload is dropped. */
	Map?: (Payload: unknown, Argument?: unknown) => unknown;
}

/**
 * Channel event rows Mountain emits that Wind's generated bridge does not
 * carry or carries without the workbench payload shape: the VFS watcher event,
 * the extension install/uninstall events and the terminal property-changed
 * event.
 */
const ExtraChannelEvents: Record<string, Record<string, ChannelEventWire>> = {
	extensions: {
		onDidInstallExtensions: {
			Channel: "sky://extensions/installed",

			Map: MapInstallExtensionsEvent,
		},

		onDidUninstallExtension: {
			Channel: "sky://extensions/uninstalled",

			Map: MapUninstallExtensionEvent,
		},

		onInstallExtension: {
			Channel: "sky://extensions/installed",

			Map: MapInstallExtensionEvent,
		},

		onUninstallExtension: {
			Channel: "sky://extensions/uninstalled",

			Map: MapUninstallExtensionEvent,
		},
	},

	file: {
		fileChange: { Channel: "sky://vfs/fileChange", Map: MapFileChanges },
	},

	localFilesystem: {
		fileChange: { Channel: "sky://vfs/fileChange", Map: MapFileChanges },
	},

	localPty: {
		onDidChangeProperty: {
			Channel: "sky://terminal/property-changed",

			Map: MapProcessProperty,
		},
	},
};

/** Look up one channel event wire: the local extras first, then Wind's generated bridge. */
function ResolveChannelEvent(
	Channel: string,

	Event: string,
): ChannelEventWire | undefined {
	const Extra = ExtraChannelEvents[Channel]?.[Event];

	if (Extra) return Extra;

	return (
		ChannelEventBridge as unknown as Record<
			string,
			Record<string, ChannelEventWire>
		>
	)[Channel]?.[Event];
}

/**
 * Subscribe one Tauri event wire and return a synchronous release function.
 * The release is idempotent and also handles disposal before
 * `TauriEventListen` resolves.
 */
function SubscribeWire(
	Wire: ChannelEventWire,

	OnFire: (Payload: unknown) => void,

	Argument?: unknown,
): () => void {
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
}

/** Subscribe one channel event through the extras/bridge table. */
function SubscribeChannelEvent(
	Channel: string,

	Event: string,

	OnFire: (Payload: unknown) => void,

	Argument?: unknown,
): () => void {
	const Wire = ResolveChannelEvent(Channel, Event);

	if (!Wire) return () => {};

	return SubscribeWire(Wire, OnFire, Argument);
}

/**
 * Mountain's `MountainIPCInvoke` expects a positional `Vec<Value>` in
 * the `params` field. VS Code's ChannelClient sends the single `arg`
 * object as the body - wrap it in a one-element array so the Mountain
 * handler receives the argument at index 0. Methods whose handler
 * takes no arguments collapse to `[]`.
 *
 * The file-system `watch`/`unwatch` methods need one adaptation:
 * `DiskFileSystemProviderClient` sends `[sessionId, requestId, resource,
 * options]` and `[sessionId, requestId]`. Mountain's `file:watch` accepts that
 * four-argument shape (returning a session-scoped `<sessionId>:<requestId>`
 * handle) and `file:unwatch` reads `[handle]`; `unwatch` resolves the
 * remembered handle for the request id here so every other channel keeps the
 * generic shape.
 */
function CoerceTauriParameters(
	Channel: string,

	Method: string,

	Body: unknown,
): unknown[] {
	if (Body === undefined || Body === null) {
		return [];
	}

	const Prefix = ResolveRoute(Channel);

	if (Prefix === "file" && Method === "watch") {
		// Pass VS Code's `[sessionId, requestId, resource, options]` through so
		// Mountain's `file:watch` can return a session-scoped handle
		// (`<sessionId>:<requestId>`) that file-change filtering can match.
		return (Array.isArray(Body) ? Body : [Body]).map(ToTauriValue);
	}

	if (Prefix === "file" && Method === "unwatch") {
		const Args = Array.isArray(Body) ? Body : [Body];

		if (Args.length >= 2 && typeof Args[1] === "string") {
			const Handle = WatchHandles.get(Args[1]);

			if (Handle !== undefined) {
				WatchHandles.delete(Args[1]);

				return [Handle];
			}

			// The watch call never reached Mountain (or failed); unwatch has
			// nothing to release and Mountain's handler treats an empty token
			// as a no-op ack.
			return [];
		}

		return Args.map(ToTauriValue);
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

/** `vscode:*` control channels forwarded to real Mountain `nativeHost:*` handlers. */
const VSCodeSendCommands: Record<string, string> = {
	"vscode:openDevTools": "nativeHost:openDevTools",

	"vscode:reloadWindow": "nativeHost:reload",

	"vscode:toggleDevTools": "nativeHost:toggleDevTools",
};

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

/** Control channels served internally by this polyfill, never by a Tauri event. */
const InternalVSCodeChannels: ReadonlySet<string> = new Set([
	"vscode:hello",

	"vscode:message",

	"vscode:createSharedProcessChannelConnection",

	"vscode:createSharedProcessChannelConnectionResult",
]);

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
	/** EventListen request id to its release, for this port only. */
	const Subscriptions: Map<number, () => void> = new Map();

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

			const RequestID = Number(HeaderArr[1] ?? 0);

			const ChannelName = String(HeaderArr[2] ?? "");

			const MethodName = String(HeaderArr[3] ?? "");

			// RequestType.EventListen = 102
			if (HeaderArr[0] === 102) {
				const Release = SubscribeChannelEvent(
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

	/** Once-listener wrappers by channel: original listener to registered wrapper. */
	onceWrappers = new Map<string, Map<unknown, unknown>>();

	/** Binary-IPC event subscriptions: EventListen request id to its release. */
	eventSubscriptions = new Map<number, () => void>();

	/** Binary-IPC request ids cancelled by PromiseCancel (101) before reply. */
	cancelledRequests = new Set<number>();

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
	private handleBinaryIPC(Buffer: ArrayBuffer): void {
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

				this.subscribeBinaryEvent(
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
	 * `IPC/ChannelEvent.ts`), the same table `TauriMainProcessService` reads,
	 * plus the local extra rows in `ExtraChannelEvents`. A channel event with
	 * no entry has no wire and never fires.
	 */
	private subscribeBinaryEvent(
		RequestID: number,

		ChannelName: string,

		EventName: string,

		Argument?: unknown,
	): void {
		if (!ResolveChannelEvent(ChannelName, EventName)) return;

		const Release = SubscribeChannelEvent(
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
				this.handleBinaryIPC(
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

			const RequestIdentifier =
				typeof Obj?.RequestIdentifier === "string" &&
				Obj.RequestIdentifier.length > 0
					? Obj.RequestIdentifier
					: undefined;

			// Sky's `InstallCommands` bridge owns every round-trip command
			// request: it runs the command through the workbench command
			// service and resolves Mountain's pending request with the real
			// serialized result. Executing it here as well would run the
			// command twice and race the reply, so only fire-and-forget
			// payloads go through the upstream `vscode:runAction` listener.
			if (RequestIdentifier) return;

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
	const VSCodeGlobal = (
		window as unknown as {
			vscode?: {
				ipcMessagePort?: {
					acquire?: (ResponseChannel: string, Nonce: string) => void;
				};
			};
		}
	).vscode;

	const MessagePortAPI = VSCodeGlobal?.ipcMessagePort;

	if (MessagePortAPI && typeof MessagePortAPI.acquire === "function") {
		const OriginalAcquire = MessagePortAPI.acquire.bind(MessagePortAPI);

		MessagePortAPI.acquire = (ResponseChannel: string, Nonce: string) => {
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
