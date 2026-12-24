//! # Rewrite::Shapes::Payload::Live::Targets

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Payload::Contract::Entry::Struct as Entry;


/// Whether one payload entry targets `Module`.
pub(crate) fn Fn(Entry:&Entry, Module:&str) -> bool {
	Entry.Modules.iter().any(|Suffix| Module.ends_with(Suffix))
}
