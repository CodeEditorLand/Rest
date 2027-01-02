/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer.ts: polyfill for Electron's `ipcRenderer` with a VS Code binary-IPC loopback; thin router over the decomposed renderer leaves.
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
 * - Binary IPC loopback: a `(channel, method)` pair is routed through `ResolveRoute` to `<prefix>:<method>` and invoked with positional params, answering PromiseSuccess (201) / PromiseError (202); a pair with no route falls through to the refusal sentinel in `getStubResponse`, answering PromiseError (202) naming the channel and method instead of a synthetic success; EventListen (102) subscribes to `ChannelEventBridge` (Wind's generated channel-event table, including the extension, VFS watcher and terminal property-changed rows) and emits EventFire (204); EventDispose (103) releases the subscription; PromiseCancel (101) marks the request id cancelled so the late PromiseSuccess/PromiseError frame is dropped instead of emitted.
 * - Utility-process worker loopback: `utilityProcessWorker:createWorker` stays pending until the matching `utilityProcessWorker:disposeWorker` for the same window resolves it with `{ reason: { code: 0 } }` (or PromiseCancel drops it); the worker's MessagePort is served by the same channel loopback, so `vscode:createUtilityProcessWorkerMessageChannelResult` acquires a port that routes `<channel>:<method>` to Mountain (the stock `localTranscription` channel reaches Mountain's typed unavailable backend instead of hanging).
 * - File-system channel adaptation: `localFilesystem`/`file` `watch` calls pass VS Code's `[sessionId, requestId, resource, options]` through to Mountain's `file:watch` (which returns a session-scoped `<sessionId>:<requestId>` handle for that shape), and the returned watcher handle is remembered per `requestId`; `unwatch([sessionId, requestId])` sends the remembered handle, and `unwatch([handle])` passes the handle through.
 * - `sharedProcessTunnel` (Electron shared-process tunnel service) has no registry prefix and no Mountain handler: Remote Tunnels and process tunnels are disabled, so the pair falls through to the refusal sentinel.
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
 *
 * Implementation lives under `IPCRenderer/`: the binary wire codec in
 * `Function/Codec/`, channel routing and Tauri parameter adaptation in
 * `Function/Routing/`, watch-handle bookkeeping in `Function/Watch/`, channel
 * event wires in `Function/ChannelEvent/`, the shared-process port loopback in
 * `Function/SharedProcess/`, the renderer class in `Class/`, the accessor and
 * installer entry in `Function/`, contracts in `Interface/` and `Type/`, and
 * wire constants and mutable module state in `Value/`. This module remains the
 * bundle entry: it re-exports the public API and installs the shim on import.
 */

import InstallIPCRendererShim from "./IPCRenderer/Function/InstallIPCRendererShim.js";

export { default as getIPCRenderer } from "./IPCRenderer/Function/GetIPCRenderer.js";

export { InstallIPCRendererShim as installIPCRendererShim };

/** The renderer implementation, exported for tests and embedding. */
export { default as IPCRendererClass } from "./IPCRenderer/Class/IPCRendererImpl.js";

/** The binary IPC codec, exported for tests and embedding. */
export { default as BuildIPCMessage } from "./IPCRenderer/Function/Codec/BuildIPCMessage.js";

export { default as ParseIPCMessage } from "./IPCRenderer/Function/Codec/ParseIPCMessage.js";

export { default as SerializeIPC } from "./IPCRenderer/Function/Codec/SerializeIPC.js";

// Auto-install on import
if (typeof window !== "undefined") {
	InstallIPCRendererShim();
}
