//! # Rewrite::Pass::Builtin::Constants::ElectronExportAnchor: the export anchor in the electron scanner module, embedded from `ElectronExportAnchor.js`

/// The export anchor in the electron scanner module, embedded from
/// `ElectronExportAnchor.js`.
pub(crate) const Const: &str = include_str!("ElectronExportAnchor.js");

use std::path::{Path, PathBuf};
