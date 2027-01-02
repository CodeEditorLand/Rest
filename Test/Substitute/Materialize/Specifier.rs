//! # Test::Substitute::Materialize::Specifier: materialized specifier tests: backslash identity, cross-tree providers, roots and siblings

#[path = "Specifier/BackslashIdentityIsNormalised.rs"]
pub mod BackslashIdentityIsNormalised;

#[path = "Specifier/CrossTreeProviderClimbsOut.rs"]
pub mod CrossTreeProviderClimbsOut;

#[path = "Specifier/NoDirectoryIsRefused.rs"]
pub mod NoDirectoryIsRefused;

#[path = "Specifier/ProviderOutsideRootIsRefused.rs"]
pub mod ProviderOutsideRootIsRefused;

#[path = "Specifier/SiblingProviderIsOneStepAway.rs"]
pub mod SiblingProviderIsOneStepAway;
