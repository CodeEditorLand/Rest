//! # Substitute: one upstream module replaced by a provider module
//!
//! ## Contract
//!
//! - Declares the substitution modules: `Contract` (the contracts as typed
//!   data), `Infer` (a module's runtime export surface), `Install` (places the
//!   real Mountain-backed providers and replaces their upstream modules),
//!   `Materialize` (one contract as an ESM re-export), `Select` (which contract
//!   owns a module) and `Type` (the substitution shape).
//!
//! ## Limits
//!
//! - Nothing at this level: schema index; the child modules own the contracts,
//!   the selection, the verification and the materialisation.
//! - Does not write a module or copy a provider: `Apply` runs the selected
//!   contracts over a tree and `Install` places the providers the registry
//!   realises.
//!
//! Schema index: `Substitute` declares its child modules.
//!
//! Because: the service replacements are data with one shape, so Rest holds the
//! contract as data and materialises it in Rust rather than in a per-service
//! plugin.

pub mod Contract;

pub mod Infer;

pub mod Install;

pub mod Materialize;

pub mod Select;

pub mod Type;
