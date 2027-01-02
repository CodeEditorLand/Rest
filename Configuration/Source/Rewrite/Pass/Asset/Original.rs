//! # Rewrite::Pass::Asset::Original: the compiled `vscode-file` conversion anchor in `network.js`

/// The compiled `vscode-file` conversion anchor in `network.js`.
pub(crate) const Const: &str = "\t\t// Convert to `vscode-file` resource..\n\t\tif (uri.scheme === Schemas.file && ";

use std::path::{Path, PathBuf};
