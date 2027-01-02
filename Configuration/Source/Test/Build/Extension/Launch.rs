//! # Test::Build::Extension::Launch: the derived launch contract for one extension-host suite
//!
//! ## Contract
//!
//! - Declares the launch leaves: `Resolve_Workspace_Kind`, `Resolve_Proposed_API_Grants`, `Compose_Launch_Arguments` and `Compose_Web_Payload_Pairs`; each composes from the `Catalog::Suite::Struct` row.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

pub mod Compose_Launch_Arguments;

pub mod Compose_Web_Payload_Pairs;

pub mod Resolve_Proposed_API_Grants;

pub mod Resolve_Workspace_Kind;
