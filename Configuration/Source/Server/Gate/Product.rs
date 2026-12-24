//! # Server::Gate::Product



/// The capability this build realises, read from the `Product` gate.
///
/// The set and its refusal live in `Flavor`; callers compare the enum rather
/// than a spelling.
pub fn Fn() -> crate::Flavor::Enum {
	crate::Flavor::Enum::Parse(&R!(std::env::var("Product") |> Default))
}

use crate::Artifact;
use crate::Compiler;
use crate::Configuration;
use crate::Extension;
use crate::Layout;
