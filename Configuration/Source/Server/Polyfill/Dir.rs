//! # Server::Polyfill::Dir


/// The payload directory the tree carries: `<Target>/rewrite`.
pub fn Fn(Target:&Path) -> PathBuf { Target.join("rewrite") }

use std::path::Path;
use std::path::PathBuf;
