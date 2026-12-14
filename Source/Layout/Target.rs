//! # Layout::Target: the tree this build produces
//!
//! ## What this is
//!
//! The product tree a build writes and every consumer reads: the compiled
//! `out/` modules, the placed `extensions/`, and the descriptors beside them.
//!
//! ## Why it exists
//!
//! It was a private `const Root` in `Extensions`, `Server` and
//! `Artifact::Server` - three identical declarations, and `Reach` held a fourth
//! copy with `/out` already appended.
//!
//! ## What it refuses
//!
//! - A sibling Element's tree: the product segment is kept because it names
//!   what the tree is, but the package it sits in is Rest's own. The state
//!   machine stays one-directional - Rest writes here and hands the tree on,
//!   and nothing reads another Element's `Target`.
//! - A second layout: `Artifact::Server` derives every destination from this
//!   one root, so the compile output and the placements cannot drift apart.

/// The tree the product runs from - Rest's own package, at the product path
/// `Element/Rest/Target/Microsoft/VSCode`.
pub const Const:&str = "../Rest/Target/Microsoft/VSCode";
