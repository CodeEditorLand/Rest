//! # Test::Model::Support::Projected: gate a committed projection against its rendering, or write it first when `LAND_MODEL_WRITE` is set in the environment (the regeneration switch)

/// Gate a committed projection against its rendering, or write it first when
/// `LAND_MODEL_WRITE` is set in the environment (the regeneration switch).
pub fn Fn(ElementDir: &Path, File: &str, Text: &str) {
	if std::env::var("LAND_MODEL_WRITE").is_ok() {
		std::fs::write(&ElementDir.join("Model").join(File), Text)
			.expect("writes the projection");
	}

	Projective::File::Gate::Fn(ElementDir, File, Text)
		.expect("the committed projection is current");
}

use std::path::Path;
