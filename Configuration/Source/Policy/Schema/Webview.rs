//! # Policy::Schema::Webview: webview policy table: anchored service-worker patch edits
//!
//! ## Contract
//!
//! - `ServiceWorkerEdit`: anchored rewrites of the upstream webview service-worker patch.
//!
//! ## Limits
//!
//! - Each family declares its own `Kind`, `ImplKind`, `Preset` and `Containers` leaves.

pub mod ServiceWorkerEdit;
