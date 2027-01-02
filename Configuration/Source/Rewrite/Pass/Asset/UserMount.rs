//! # Rewrite::Pass::Asset::UserMount: the dev-server URL prefix that mounts the user extensions root

/// The dev-server URL prefix that mounts the user extensions root.
pub(crate) const Const: &str = "/Local/extensions/";

use std::path::{Path, PathBuf};
