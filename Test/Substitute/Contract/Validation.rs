//! # Test::Substitute::Contract::Validation: substitute validation tests: absolute, duplicate, parent, volume and self-substitution refusals

#[path = "Validation/AbsoluteModuleIsRefused.rs"]
pub mod AbsoluteModuleIsRefused;

#[path = "Validation/DuplicateExportIsRefused.rs"]
pub mod DuplicateExportIsRefused;

#[path = "Validation/ParentTraversalIsRefused.rs"]
pub mod ParentTraversalIsRefused;

#[path = "Validation/SelfSubstitutionIsRefused.rs"]
pub mod SelfSubstitutionIsRefused;

#[path = "Validation/VolumeModuleIsRefused.rs"]
pub mod VolumeModuleIsRefused;
