//! # Substitute: one upstream module replaced by a provider module
//!
//! ## What this is
//!
//! The typed substitution contract, the materialisation that turns it into a
//! re-export module, and the contracts already moved out of the retired
//! TypeScript pipeline.
//!
//! ## Why it exists
//!
//! The service replacements are seven plugins with one shape: an
//! original module, a provider module, the exports that must survive, and a
//! companion copy that places the provider. The shape is data, so Rest holds
//! it as data and materialises it in Rust; the plugin becomes a registry
//! entry, not an implementation.
//!
//! ## What it refuses
//!
//! - A hand-written specifier: the placement computes it.
//! - A copy step beside the contract: provider placement is a consequence of
//!   the two identities, not a second declaration.
//! - A silent no-op: a contract that cannot be realised returns `Refused` with
//!   its reason.
//!
//! Schema index: `Substitute` declares its child modules.

pub mod Contract;

pub mod Infer;

pub mod Materialize;

pub mod Select;

pub mod Type;
