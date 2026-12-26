//! # Modules::Resolves: whether a package resolves from the workspace node_modules

/// Whether a package resolves from the workspace `node_modules`.
pub fn Fn(Name:&str) -> bool {

	Roots().iter().any(|Root| Root.join(Name).join("package.json").is_file())
}

use super::Roots::Fn as Roots;
