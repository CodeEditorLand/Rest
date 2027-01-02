//! # Policy::Schema::Exclude::BuiltInOmission::Containers: wrap the BuiltInOmission policy rows as Container rows

// Wrap every built-in omission decision as an `Container<Struct>`.
crate::Define_Rest_Projection!(pub Fn, Struct, wrap crate::Exclude::BuiltIn::Entries.iter(), |Entry: &crate::Exclude::BuiltIn::Entry| format!("BuiltInOmission@{}", Entry.Directory), |Entry| *Entry, |Entry| Common::NoticeSupport::Rule_Of(Entry.Capability, "All"), |Entry| Common::NoticeSupport::Origin_Of("Rest.Exclude.BuiltIn"));

use super::Kind::Struct;
