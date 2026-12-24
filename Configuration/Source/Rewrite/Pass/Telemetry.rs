//! # Rewrite::Pass::Telemetry: the 1DS telemetry endpoints point at an unreachable host
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the one owned module
//!   `vs/platform/telemetry/common/1dsAppender.js` under `Root` so the two
//!   1DS endpoint literals (`https://mobile.events.data.microsoft.com/...`) point
//!   at the unreachable `https://telemetry.invalid/...` host instead.
//! - `MUST` be marker-guarded (`/* LAND_TELEMETRY_ENDPOINT_BLOCKED */`) and
//!   idempotent: a module that already carries the marker, or carries neither
//!   endpoint, is reported `Unchanged`.
//! - Refuses a missing module or a skip by returning `Report::default()`
//!   (mechanism: `let Ok(Text) = ... else`).
//!
//! ## Limits
//!
//! - Rewrites the endpoint literals only; the appender code itself is unchanged
//!   (an event that is sent still fails its POST).
//! - The runtime `Wind/Shim/NetworkProxy` telemetry blocklist (stale hosts
//!   `dc.services.visualstudio.com`/`vortex.data.microsoft.com`, matching
//!   nothing in the compiled tree) is separate and may be dropped once this
//!   pass is in the tree.

pub mod Report;

pub mod Marker;

pub mod Hosts;

pub mod Files;

#[cfg(test)]
#[path = "Telemetry/Tests/Tests.rs"]
mod Tests;
