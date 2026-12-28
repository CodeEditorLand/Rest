//! # Extension::Builtin::Mode: how a build treats missing pinned archives
//!
//! ## Contract
//!
//! - `Enum`: `Auto` (verified cache, then gallery, soft-skip missing), `Cache`
//!   (verified cache only, soft-skip missing), `Require` (verified cache, then
//!   gallery, fail the build on a missing or unverified pin) and `Off` (stage
//!   nothing).
//! - `Parse::Fn(&str) -> Enum`: case-insensitive parsing of the documented
//!   values; empty or unknown text falls back to `Auto`.
//! - `Fn() -> Enum`: reads `LandBuiltinExtensionMode` from the process
//!   environment.
//! - `Offline::Fn() -> bool`: reads `LandBuiltinExtensionOffline` as a truthy
//!   switch (`1`, `on`, `true`, `yes`) that disables network access in any
//!   mode.
//!
//! ## Limits
//!
//! - Mode selection only; the staging operation owns the actual policy.
//! - `Off` is the only value that skips reading pins or touching the tree.

/// The staging mode selected for this build.
pub mod Enum;

/// Parse one mode spelling.
pub mod Parse;

/// Read `LandBuiltinExtensionMode`.
pub mod Fn;

/// Read `LandBuiltinExtensionOffline`.
pub mod Offline;
