//! # Rewrite::Pass::Builtin::Constants::ElectronImportAnchor: the import anchor in the electron scanner module, embedded from `ElectronImportAnchor.js`

/// The import anchor in the electron scanner module, embedded from
/// `ElectronImportAnchor.js`.
pub(crate) const Const: &str = include_str!("ElectronImportAnchor.js");

use std::path::{Path, PathBuf};
