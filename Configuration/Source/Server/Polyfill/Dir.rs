//! # Server::Polyfill::Dir

use std::path::Path;
use std::path::PathBuf;


/// The payload directory the tree carries: `<Target>/rewrite`.
pub fn Fn(Target:&Path) -> PathBuf { Target.join("rewrite") }
