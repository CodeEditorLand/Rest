//! # Test::FactSnapshot::SidePassCache::Support::Row: lifecycle phase, extension and surface store row fixtures
//!
//! ## Contract
//!
//! - `ExtensionRow`: the `pub.ext` extension catalog row in `ext.a`.
//! - `LifecycleRow`: one lifecycle phase row with origin
//!   `vs/workbench/services/lifecycle/common/lifecycle.ts#LifecyclePhase.<Name>`.
//! - `SurfaceRow`: the `RendererMain/registerChannel/surface.demo` surface row.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Row/ExtensionRow.rs"]
pub mod ExtensionRow;

#[path = "Row/LifecycleRow.rs"]
pub mod LifecycleRow;

#[path = "Row/SurfaceRow.rs"]
pub mod SurfaceRow;
