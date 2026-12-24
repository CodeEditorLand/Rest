//! # Server::Gate::Exclude


use crate::Artifact;
use crate::Compiler;
use crate::Configuration;
use crate::Extension;
use crate::Layout;


/// The fragments the compile skips.
///
/// `/test/` rather than `test`: the matcher is a substring of the full path,
/// so a bare `test` would also swallow `latest/`. The test corpus does not
/// belong in a served product.
pub(crate) const Const:&[&str] = &["node_modules", ".d.ts", "/test/"];
