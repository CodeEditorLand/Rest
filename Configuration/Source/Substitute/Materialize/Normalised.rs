//! # Substitute::Materialize::Normalised: one spelling of a module identity: forward slashes, no leading `./`

/// One spelling of a module identity: forward slashes, no leading `./`.
pub(crate) fn Fn(Module: &str) -> String { Spatial::Path::Module::Fn(Module) }

use bbtree::unsync::BBTreeSet;

use crate::Substitute::Type;
