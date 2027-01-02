//! # Test::Substitute::Materialize::Module: module

#[path = "Module/EmptyExportsIsRefused.rs"]
pub mod EmptyExportsIsRefused;

#[path = "Module/EmptyModuleIsRefused.rs"]
pub mod EmptyModuleIsRefused;

#[path = "Module/RenameIsForwardedAsAlias.rs"]
pub mod RenameIsForwardedAsAlias;

#[path = "Module/SameNameIsForwardedBare.rs"]
pub mod SameNameIsForwardedBare;
