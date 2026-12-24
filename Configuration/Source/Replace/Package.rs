//! # Replace::Package: the package-root layouts this product differs between

/// The two package-root layouts this product differs between.
pub mod PackageRoot;

/// The package names that hang off the root.
pub mod Packages;

/// The witness layout: upstream against the current deployment.
pub mod Witness;

/// The rules implied by one difference of layout.
pub mod Rules;

/// The witness rules: the four corrections for the witness layout.
pub mod NodeModules;

/// The marker the node-modules rewrite carries.
pub mod NodeModulesMarker;
