use std::path::{Path, PathBuf};

use crate::Support::Write::Fn as Write;

pub mod At;
pub mod ImplDrop;
pub mod New;

/// A scratch directory removed when the test ends.
pub struct Struct {
	/// The scratch directory this fixture owns.
	Root:PathBuf,
}
