//! # Test::Substitute::Materialize::Module: materialized module tests: empty exports/module refusals and alias/bare forwarding

#[path = "Module/EmptyExportsIsRefused.rs"]
pub mod EmptyExportsIsRefused;

#[path = "Module/EmptyModuleIsRefused.rs"]
pub mod EmptyModuleIsRefused;

#[path = "Module/RenameIsForwardedAsAlias.rs"]
pub mod RenameIsForwardedAsAlias;

#[path = "Module/SameNameIsForwardedBare.rs"]
pub mod SameNameIsForwardedBare;
