//! # Policy::Schema::Telemetry: telemetry rewrite policy tables: endpoint hosts and 1DS bundle subpaths
//!
//! ## Contract
//!
//! - `Host`: endpoint host literals the telemetry rewrite replaces.
//! - `Subpath`: 1DS browser bundle subpaths the telemetry rewrite repairs.
//!
//! ## Limits
//!
//! - Each family declares its own `Kind`, `ImplKind`, `Preset` and `Containers` leaves.

pub mod Host;

pub mod Subpath;
