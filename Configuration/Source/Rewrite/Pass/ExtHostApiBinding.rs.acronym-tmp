//! # Rewrite::Pass::ExtHostAPIBinding: Land-owned vscode API binding for shared extension packages
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the compiled Node extension-host
//!   modules `vs/workbench/api/common/extHostRequireInterceptor.js` and
//!   `vs/workbench/api/node/extHostExtensionService.js` under `Root`.
//! - The interceptor records the extension whose CommonJS entry is loading,
//!   binds `require('vscode')` from a shared package outside every extension
//!   root to that extension, and records the package root.
//! - The extension service evicts recorded package roots from Node's require
//!   cache before loading the next extension and clears the loading extension
//!   in `finally`, so every extension gets its own API-bound copy.
//! - `MUST` be marker-guarded (`/* LAND_EXTHOST_API_BINDING */`) and
//!   idempotent. A module already carrying Land's behavior (marker or the
//!   generated helper names, including the canonical fix in the pinned Editor
//!   source) is reported `Unchanged` and never duplicated.
//! - `Skip` (the `Disable` gate) leaves both modules untouched. A missing pair
//!   or a changed anchor is reported in `Refused` instead of silently shipping
//!   a half-applied rewrite.
//!
//! ## Limits
//!
//! - Owns only these two compiled modules and their CommonJS-loading path.
//! - Anchors target Rest's standard compiled output; a minified or structurally
//!   changed upstream module is refused and needs this pass updated.
//!
//! Because: upstream VS Code attributes a hoisted shared package's
//! `require('vscode')` to the default extension and caches that package once.
//! Land's built-in extensions share those packages, so the binding must be
//! per-extension. The canonical fix lives in the pinned Editor TypeScript
//! sources; this pass keeps clean or older compiled Editor output covered and
//! treats canonical output as already applied.

pub mod Files;

pub mod Marker;

pub mod Report;

#[cfg(test)]
#[path = "ExtHostAPIBinding/Tests/Tests.rs"]
mod Tests;
