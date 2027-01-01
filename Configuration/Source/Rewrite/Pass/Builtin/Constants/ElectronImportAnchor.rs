//! # Rewrite::Pass::Builtin::Constants::ElectronImportAnchor

/// The import anchor in the electron scanner module, embedded from
/// `ElectronImportAnchor.js`.
pub(crate) const Const: &str = include_str!("ElectronImportAnchor.js");

use std::path::{Path, PathBuf};
