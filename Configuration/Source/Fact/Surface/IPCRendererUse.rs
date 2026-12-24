//! # Fact::Surface::IPCRendererUse: `ipcRenderer.invoke/send/on` callers
//!
//! ## Contract
//!
//! - `From(<Text>, &Program, <Relative>, &BBTreeMap) ->
//!   Vec<Store::Inventory::Surface::Type>`: every
//!   `ipcRenderer.invoke/send/sendSync/on(<Key>, ...)` call as surface rows:
//!   plane `RendererMain`, mechanism `ipcRenderer`, key `<Key>`, method the
//!   call name, source `<Relative>:<Line>`.
//! - `MUST` resolve `<Key>` through the literal, file-local constant or enum
//!   table forms (`Match::Extract::Key::Fn` with value form `Const`).
//! - Refuses a call whose receiver is not the identifier `ipcRenderer`, a
//!   method outside `invoke`/`send`/`sendSync`/`on`, and a first argument that
//!   is not a constant key (mechanism: `match`/`Option`).
//!
//! ## Limits
//!
//! - The row's owner and signature are left empty, and the provider is
//!   `Unknown`.
//! - Only a direct `ipcRenderer` identifier receiver is recognised.
//!
//! Because: the renderer's Electron IPC calls are the caller side of the
//! channel inventory; `registerChannel` records only the handler side.

pub mod Collector;

pub mod From;
