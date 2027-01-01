//! # Boundary::Check: hard boundary gate for Rest

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
pub fn Fn(RestRoot: &Path) -> Result<String, String> {

	Common::Boundary::Check_Named(RestRoot, "rest", true)
}

use std::path::Path;
