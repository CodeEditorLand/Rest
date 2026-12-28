impl Struct {

	/// Create an empty scratch directory for one test.
	pub fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("rest-server-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("root");

		Self { Root }
	}
}

use std::path::{Path, PathBuf};

use super::Struct;
