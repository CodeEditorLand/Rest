//! # Boundary::Report: product-plane boundary report for Rest

use std::path::Path;

use super::Summary::Type as Summary;

/// Builds the boundary report for `RestRoot`.
pub fn Fn(RestRoot:&Path) -> Result<Summary, String> {
	Common::Boundary::Report_With(RestRoot, true)
}
