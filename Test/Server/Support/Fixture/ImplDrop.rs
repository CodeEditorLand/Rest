impl Drop for SupportFixtureRow {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

use std::path::{Path, PathBuf};

use super::SupportFixtureRow;
