//! # Policy::Schema::Extension::EntrySource::Containers: wrap the EntrySource policy rows as Container rows

crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Extension::Browser::ENTRY_SOURCES
		.iter(), |Row: &(&str, &str, &str)| format!("ExtensionEntrySource@{}", Row.0), |Row| *Row);

use super::{Kind::Struct, Preset::Struct as Preset};
