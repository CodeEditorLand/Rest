//! # Rewrite::Pass::Asset::Original

use std::path::Path;
use std::path::PathBuf;


/// The compiled `vscode-file` conversion anchor in `network.js`.
pub(crate) const Const:&str = "\t\t// Convert to `vscode-file` resource..\n\t\tif (uri.scheme === Schemas.file && ";
