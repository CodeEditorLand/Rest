//! # Prerequisite: the artifacts upstream generates before it compiles
//!
//! ## Contract
//!
//! - Declaration-only module: exposes `Proposal` and `ExtensionPoint` as its
//!   children.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Proposal` owns the API proposal
//!   registry and `ExtensionPoint` owns the extension point registry.
//!
//! Schema index: `Prerequisite` declares its child modules.
//!
//! Because: `compile-client` in Microsoft's build runs generators before it
//! transpiles, and the sources import their outputs.

pub mod Proposal;

pub mod ExtensionPoint;
