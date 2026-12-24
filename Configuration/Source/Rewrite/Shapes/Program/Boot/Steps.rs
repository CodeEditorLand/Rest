//! # Rewrite::Shapes::Program::Boot::Steps: Steps category router
//!
//! ## Contract
//!
//! - Declares the `Steps` children of `Rewrite::Shapes::Program::Boot`:
//!   `Boot_Listeners`, `Boot_ResolveConfig`, `Boot_Backfill`,
//!   `Boot_ImportModule`, `Boot_ImportDone`; each is read from
//!   `Boot/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Boot_Listeners.rs"]
pub mod Boot_Listeners;

#[path = "Boot_ResolveConfig.rs"]
pub mod Boot_ResolveConfig;

#[path = "Boot_Backfill.rs"]
pub mod Boot_Backfill;

#[path = "Boot_ImportModule.rs"]
pub mod Boot_ImportModule;

#[path = "Boot_ImportDone.rs"]
pub mod Boot_ImportDone;
