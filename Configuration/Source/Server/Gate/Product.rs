//! # Server::Gate::Product: the capability this build realises, read from the `Product` gate

/// The capability this build realises, read from the `Product` gate.
///
/// The set and its refusal live in `Flavor`; callers compare the enum rather
/// than a spelling.
pub fn Fn() -> crate::Flavor::RestFlavor {
	crate::Flavor::RestFlavor::Parse(
		&R!(Hosted::Environment::Read::String("Product") |> Default),
	)
}

use crate::{Artifact, Compiler, Configuration, Extension, Layout};
