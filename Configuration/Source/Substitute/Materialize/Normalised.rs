//! # Substitute::Materialize::Normalised


/// One spelling of a module identity: forward slashes, no leading `./`.
pub(crate) fn Fn(Module:&str) -> String {
	Module.replace('\\', "/").trim_start_matches("./").to_string()
}

use bbtree::unsync::BBTreeSet;

use crate::Substitute::Type;
