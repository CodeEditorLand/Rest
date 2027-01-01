//! # Boundary::Report: product-plane boundary report for Rest

/// Builds the boundary report for `RestRoot`.
pub fn Fn(RestRoot: &Path) -> Result<Summary, String> {

	Common::Boundary::Report_With(RestRoot, true)
}

use std::path::Path;

use super::Summary::BoundarySummaryType as Summary;
