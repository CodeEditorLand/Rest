//! # Rewrite::Pass::Telemetry: the 1DS telemetry endpoints point at an unreachable host
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the one owned module
//!   `vs/platform/telemetry/common/1dsAppender.js` under `Root` so the two
//!   1DS endpoint literals (`https://mobile.events.data.microsoft.com/...`) point
//!   at the unreachable `https://telemetry.invalid/...` host instead, and so
//!   the web appender's AMD bundle subpaths match the installed 4.x 1DS
//!   packages (`bundle/ms.core.min.js` -> `bundle/es5/ms.core.min.js`,
//!   `bundle/ms.post.min.js` -> `bundle/es5/ms.post.min.js`).
//! - `MUST` be marker-guarded (`/* LAND_TELEMETRY_ENDPOINT_BLOCKED */`) and
//!   idempotent: a module that already carries the marker and the 4.x bundle
//!   subpaths, or carries none of the owned literals, is reported `Unchanged`.
//!   A marked module that still carries a legacy bundle subpath is repaired
//!   without adding a second marker.
//! - Refuses a missing module or a skip by returning `Report::default()`
//!   (mechanism: `let Ok(Text) = ... else`).
//!
//! ## Limits
//!
//! - Rewrites only the endpoint and bundle-subpath literals; the appender code
//!   itself is unchanged (an event that is sent still fails its POST).
//! - The runtime `Wind/Shim/NetworkProxy` telemetry blocklist (stale hosts
//!   `dc.services.visualstudio.com`/`vortex.data.microsoft.com`, matching
//!   nothing in the compiled tree) is separate and may be dropped once this
//!   pass is in the tree.

pub mod Report;

pub mod Marker;

pub mod Hosts;

pub mod Subpaths;

pub mod Files;

#[cfg(test)]
#[path = "Telemetry/Tests/Tests.rs"]
mod Tests;
