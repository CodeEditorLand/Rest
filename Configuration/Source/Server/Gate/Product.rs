//! # Server::Gate::Product

/// The capability this build realises, read from the `Product` gate.
///
/// The set and its refusal live in `Flavor`; callers compare the enum rather
/// than a spelling.
pub fn Fn() -> crate::Flavor::Enum {
	crate::Flavor::Enum::Parse(
		&R!(Hosted::Environment::Read::String("Product") |> Default),
	)
}

use crate::{Artifact, Compiler, Configuration, Extension, Layout};
