//! # Test::Substitute::Materialize::Contract: materialized contract tests: placement, export surface, registration surface and determinism

#[path = "Contract/EveryMovedContractKeepsItsPlacement.rs"]
pub mod EveryMovedContractKeepsItsPlacement;

#[path = "Contract/ExportSurfaceStillMaterialises.rs"]
pub mod ExportSurfaceStillMaterialises;

#[path = "Contract/RegistrationSurfaceIsNotRealisedAsAReExport.rs"]
pub mod RegistrationSurfaceIsNotRealisedAsAReExport;

#[path = "Contract/SameInputSameBytes.rs"]
pub mod SameInputSameBytes;
