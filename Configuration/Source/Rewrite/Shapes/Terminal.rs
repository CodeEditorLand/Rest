//! # Rewrite::Shapes::Terminal: bypass Electron's MessagePort pty-host connection
//!
//! ## Contract
//!
//! - `Apply(Module, Text) -> Option<Effect>`: owns
//!   `workbench/contrib/terminal/electron-browser/localTerminalBackend.js`;
//!   replaces the whole `async _connectToDirectProxy()` method with the method
//!   extracted from the compiled `Program/Terminal/Body.ts` program (mechanism:
//!   OXC `MethodDefinition` span replace through `Patch`). The program is read
//!   from the live payload directory
//!   (`RestPayloadDir/Program/Terminal/Body.js`) when a watch session wrote it
//!   there, else the compile-time embedded copy (mechanism: `Live_Compiled`).
//! - `Effect::Rewritten` when the method was replaced, `Satisfied` when the
//!   `[Land] Bypass acquirePort` marker is already present, `Refused` when the
//!   method or its closing brace cannot be found, `None` for any other module.
//! - `MUST NOT` rewrite twice: the marker is the evidence (mechanism:
//!   `Text.contains`).
//! - Declares the `Terminal` categories `Matching` (marker, signature, module
//!   suffix, owned module and embedded program), `Transform` (effect, apply and
//!   body); each category router declares its children from
//!   `Terminal/<Child>.rs`.
//! - Public re-export contract: `pub use Matching::*;`, `pub use Transform::*;`
//!   preserve every old path `Terminal::<Child>`.
//! - `Tests` remains a private `cfg(test)` root child and is not re-exported.
//!
//! ## Limits
//!
//! - The method is matched by class-method name, not by its full signature: an
//!   `async _connectToDirectProxy` method in any class is replaced.
//! - Applies whenever the module is compiled; the module is only loaded by the
//!   Electron workbench route, so a non-Electron tree carries the patched file
//!   unused.
//!
//! Because: Tauri has no Electron utility process or
//! `vscode:createPtyHostMessageChannel` MessagePort; `acquirePort` never
//! resolves and every terminal call hangs unless the method routes through
//! `_localPtyService` instead.

pub mod Matching;

pub mod Transform;

#[cfg(test)]
#[path = "Terminal/Tests/Tests.rs"]
mod Tests;

pub use Matching::*;

pub use Transform::*;
