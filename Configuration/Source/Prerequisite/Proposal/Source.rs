//! # Prerequisite::Proposal::Source: where the declarations live
//!
//! ## Contract
//!
//! - `Const: &str`: the declarations directory relative to the upstream
//!   repository root.
//!
//! ## Limits
//!
//! - Does not create, resolve or validate the directory; callers join it to
//!   their own dependency root.
//!
//! Because: one constant keeps the registry from being built from an unnamed
//! directory.

/// The declarations directory relative to the upstream repository root.
pub const Const: &str = "src/vscode-dts";
