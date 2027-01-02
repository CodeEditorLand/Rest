//! # Fact::Upstream::LifecyclePhase::Pointer: the upstream file this collector reads
//!
//! ## Contract
//!
//! - `Const: &str`: the upstream VS Code pointer
//!   `vs/workbench/services/lifecycle/common/lifecycle.ts`, used as the file
//!   prefix of every row origin (`<file>#LifecyclePhase.<Name>`).
//! - `MUST` name the real file: every row origin starts with it.
//!
//! ## Limits
//!
//! - Does not check that the file exists; `Fn` reads it and fails with `Err`
//!   when it is absent.

/// The upstream pointer of the VS Code file this collector reads.
pub const Const: &str = "vs/workbench/services/lifecycle/common/lifecycle.ts";
