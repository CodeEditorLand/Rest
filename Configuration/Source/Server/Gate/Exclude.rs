//! # Server::Gate::Exclude: the fragments the compile skips

/// The fragments the compile skips.
///
/// `/test/` rather than `test`: the matcher is a substring of the full path,
/// so a bare `test` would also swallow `latest/`. The test corpus does not
/// belong in a served product.
pub(crate) const Const: &[&str] = &["node_modules", ".d.ts", "/test/"];

use crate::{Artifact, Compiler, Configuration, Extension, Layout};
