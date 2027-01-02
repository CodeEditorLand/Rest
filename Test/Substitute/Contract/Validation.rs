//! # Test::Substitute::Contract::Validation: validation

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
