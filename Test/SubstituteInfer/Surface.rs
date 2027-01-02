//! # Test::SubstituteInfer::Surface: substitute-infer surface tests: const/class, default, star exports, functions, re-exports, type aliases and parse errors

#[path = "Surface/ConstAndClassAreVisible.rs"]
pub mod ConstAndClassAreVisible;

#[path = "Surface/DefaultIsRecorded.rs"]
pub mod DefaultIsRecorded;

#[path = "Surface/ExportStarIsOpaque.rs"]
pub mod ExportStarIsOpaque;

#[path = "Surface/NamedFunctionIsVisible.rs"]
pub mod NamedFunctionIsVisible;

#[path = "Surface/ParseErrorIsRefused.rs"]
pub mod ParseErrorIsRefused;

#[path = "Surface/ReExportSpecifiersAreVisible.rs"]
pub mod ReExportSpecifiersAreVisible;

#[path = "Surface/TypeAliasIsNotAValue.rs"]
pub mod TypeAliasIsNotAValue;
