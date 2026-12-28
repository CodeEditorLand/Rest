// Local file access: the web workbench runs inside Mountain, which serves
// the local disk over the Electron-style IPC loopback installed by the
// renderer payloads. Prefer that Mountain-backed provider so a workspace
// opened from a host path resolves real files; fall back to the browser's
// File System Access provider when no host bridge is present.
/*! LAND_MOUNTAIN_FILE_PROVIDER */
const IPCRenderer =
	(globalThis.vscode && globalThis.vscode.ipcRenderer) ||
	globalThis.__IPC_RENDERER__;

let MountainFileProviderRegistered = false;

if (
	IPCRenderer &&
	typeof IPCRenderer.send === "function" &&
	typeof IPCRenderer.on === "function"
) {

	try {
		const OnMessage = Event.fromNodeEventEmitter(
			IPCRenderer,

			"vscode:message",

			(_, Message) => VSBuffer.wrap(Message),
		);

		IPCRenderer.send("vscode:hello");

		const Connection = new IPCClient(
			new ElectronIPCProtocol(IPCRenderer, OnMessage),

			"window:1",
		);

		this._register(toDisposable(() => Connection.dispose()));

		const MountainFileProvider = this._register(
			new DiskFileSystemProviderClient(
				Connection.getChannel("localFilesystem"),

				{ pathCaseSensitive: false },
			),
		);

		fileService.registerProvider(Schemas.file, MountainFileProvider);

		MountainFileProviderRegistered = true;
	} catch (Error) {
		logService.error(
			"Failed to register the Mountain-backed file system provider",

			Error,
		);
	}
}

if (
	!MountainFileProviderRegistered &&
	WebFileSystemAccess.supported(mainWindow)
) {

	fileService.registerProvider(
		Schemas.file,

		new HTMLFileSystemProvider(indexedDB, handlesStore, logService),
	);
}
