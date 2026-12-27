//! # Rewrite::Pass::Filesystem: a Mountain-backed local disk provider for the web workbench
//!
//! ## Contract
//!
//! - `Fn(Root, Skip) -> Report`: rewrites the one owned module
//!   `vs/workbench/browser/web.main.js` under `Root` so `BrowserMain` registers
//!   a Mountain-backed `file` provider before falling back to the browser's
//!   File System Access provider.
//! - The replacement imports `IPCClient`, the Electron IPC `Protocol`, `Event`
//!   and `DiskFileSystemProviderClient`, builds a `localFilesystem` channel
//!   over the renderer's `window.vscode.ipcRenderer` (the binary-IPC loopback
//!   that `Rewrite/Polyfill/IPCRenderer` installs and that routes
//!   `localFilesystem` methods to Mountain's `file:*` handlers), and registers
//!   the resulting provider on `Schemas.file`. When no host bridge is present
//!   the upstream `HTMLFileSystemProvider` registration is kept unchanged.
//! - `MUST` be marker-guarded (`LAND_MOUNTAIN_FILE_PROVIDER`) and idempotent: a
//!   module that already carries the marker, or does not carry both the
//!   compiled import anchor and the upstream registration block, is reported
//!   `Unchanged`.
//! - Refuses a missing module or a skip by returning `Report::default()`.
//!
//! ## Limits
//!
//! - Owns one module: `vs/workbench/browser/web.main.js`. The Electron desktop
//!   route keeps its upstream `DiskFileSystemProvider` and is untouched.
//! - The provider advertises case-insensitive path semantics; Linux hosts would
//!   need the capability derived from the host platform.

/// Marker carried by the rewritten module, so a later run does not rewrite it.
pub(crate) const Marker:&str = "LAND_MOUNTAIN_FILE_PROVIDER";

/// The upstream import line the pass appends its imports after.
const Import_Anchor:&str = "import { HTMLFileSystemProvider } from \"../../platform/files/browser/htmlFileSystemProvider.js\";\n";

/// The extra imports the replacement block needs.
const Imports:&str = concat!(
	"import { Event } from \"../../base/common/event.js\";\n",
	"import { IPCClient } from \"../../base/parts/ipc/common/ipc.js\";\n",
	"import { Protocol as ElectronIPCProtocol } from \"../../base/parts/ipc/common/ipc.electron.js\";\n",
	"import { DiskFileSystemProviderClient } from \"../../platform/files/common/diskFileSystemProviderClient.js\";\n",
);

/// Upstream's browser-only `file` provider registration block.
const Registration_Anchor:&str = "\t\t// Local file access (if supported by browser)\n\t\tif (WebFileSystemAccess.supported(mainWindow)) {\n\t\t\tfileService.registerProvider(Schemas.file, new HTMLFileSystemProvider(indexedDB, handlesStore, logService));\n\t\t}\n";

/// What the filesystem-provider pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
	/// The module whose bytes were changed.
	pub Written:Vec<PathBuf>,

	/// The module that already carried the marker (or lacked an anchor).
	pub Unchanged:usize,
}

/// Rewrite `web.main.js` under `Root` to register the Mountain-backed provider.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root.join("vs/workbench/browser/web.main.js");

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		return Report::default();
	};

	if Text.contains(Marker) {
		return Report { Written:Vec::new(), Unchanged:1 };
	}

	if !Text.contains(Import_Anchor) || !Text.contains(Registration_Anchor) {
		println!(
			"warn\tfilesystem: {} has neither the marker nor both anchors; \
			 the Mountain-backed file provider was not registered",
			Path.display()
		);

		return Report { Written:Vec::new(), Unchanged:1 };
	}

	let With_Imports =
		Text.replacen(Import_Anchor, &format!("{Import_Anchor}{Imports}"), 1);

	let Rewritten =
		With_Imports.replacen(Registration_Anchor, &Registration(), 1);

	match std::fs::write(&Path, Rewritten) {
		Ok(()) => Report { Written:vec![Path], Unchanged:0 },

		Err(_) => Report::default(),
	}
}

/// The replacement registration block: a Mountain-backed `file` provider over
/// the renderer IPC loopback, with the upstream browser provider as fallback.
fn Registration() -> String {
	concat!(
		"\t\t// Local file access: the web workbench runs inside Mountain, which serves\n",
		"\t\t// the local disk over the Electron-style IPC loopback installed by the\n",
		"\t\t// renderer payloads. Prefer that Mountain-backed provider so a workspace\n",
		"\t\t// opened from a host path resolves real files; fall back to the browser's\n",
		"\t\t// File System Access provider when no host bridge is present.\n",
		"\t\t/*! LAND_MOUNTAIN_FILE_PROVIDER */\n",
		"\t\tconst IpcRenderer = (globalThis.vscode && globalThis.vscode.ipcRenderer) || globalThis.__IPC_RENDERER__;\n",
		"\t\tlet MountainFileProviderRegistered = false;\n",
		"\t\tif (IpcRenderer && typeof IpcRenderer.send === \"function\" && typeof IpcRenderer.on === \"function\") {\n",
		"\t\t\ttry {\n",
		"\t\t\t\tconst OnMessage = Event.fromNodeEventEmitter(IpcRenderer, \"vscode:message\", (_, Message) => VSBuffer.wrap(Message));\n",
		"\t\t\t\tIpcRenderer.send(\"vscode:hello\");\n",
		"\t\t\t\tconst Connection = new IPCClient(new ElectronIPCProtocol(IpcRenderer, OnMessage), \"window:1\");\n",
		"\t\t\t\tthis._register(toDisposable(() => Connection.dispose()));\n",
		"\t\t\t\tconst MountainFileProvider = this._register(new DiskFileSystemProviderClient(Connection.getChannel(\"localFilesystem\"), { pathCaseSensitive: false }));\n",
		"\t\t\t\tfileService.registerProvider(Schemas.file, MountainFileProvider);\n",
		"\t\t\t\tMountainFileProviderRegistered = true;\n",
		"\t\t\t} catch (Error) {\n",
		"\t\t\t\tlogService.error(\"Failed to register the Mountain-backed file system provider\", Error);\n",
		"\t\t\t}\n",
		"\t\t}\n",
		"\t\tif (!MountainFileProviderRegistered && WebFileSystemAccess.supported(mainWindow)) {\n",
		"\t\t\tfileService.registerProvider(Schemas.file, new HTMLFileSystemProvider(indexedDB, handlesStore, logService));\n",
		"\t\t}\n",
	)
	.to_string()
}

use std::path::{Path, PathBuf};
