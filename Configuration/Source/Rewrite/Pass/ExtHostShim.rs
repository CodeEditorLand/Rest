//! # Rewrite::Pass::ExtHostShim: skip the ext-host save participant under the Wind shim
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the one owned module
//!   `vs/workbench/api/browser/mainThreadSaveParticipant.js` under `Root` so
//!   `ExtHostSaveParticipant.participate` returns `undefined` immediately when
//!   the Wind extension-host shim is active
//!   (`globalThis.__LAND_EXTHOST_SHIM__`). The shim fakes the Ready/Initialized
//!   handshake and cannot answer `$participateInSave`, so every save otherwise
//!   waits the upstream 1750 ms timeout.
//! - `MUST` be marker-guarded (`/* LAND_EXTHOST_SHIM_SAVE */`) and idempotent:
//!   a module that already carries the marker is reported `Unchanged`, and a
//!   module that does not carry the compiled `participate` anchor is reported
//!   `Unchanged`.
//! - Refuses a missing module or a skip by returning `Report::default()`.
//!
//! ## Limits
//!
//! - Only the save participant is skipped; other extension-host RPC calls keep
//!   their upstream timeouts until a real extension host is connected.

pub mod Report;

pub mod Marker;

pub mod Original;

pub mod Replacement;

pub mod Files;

#[cfg(test)]
#[path = "ExtHostShim/Tests/Tests.rs"]
mod Tests;
