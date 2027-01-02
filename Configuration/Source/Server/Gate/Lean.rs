//! # Server::Gate::Lean: named lean deltas: optional packages a variant may drop by feature name (`Lean=LocalTranscription,Playwright`)

/// Named lean deltas: optional packages a variant may drop by feature name
/// (`Lean=LocalTranscription,Playwright`). Nothing is dropped unless the
/// variant asks for it by name.
pub(crate) const Const: &[(&str, &[&str])] = &[
	("LocalTranscription", &["foundry-local-sdk"]),
	("Playwright", &["playwright-core"]),
];

use crate::{Artifact, Compiler, Configuration, Extension, Layout};
