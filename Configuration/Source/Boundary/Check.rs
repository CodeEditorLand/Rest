//! # Boundary::Check: hard boundary gate for Rest

use std::path::Path;

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
pub fn Fn(RestRoot:&Path) -> Result<String, String> {
	Common::Boundary::Check_Named(RestRoot, "rest", true)
}
