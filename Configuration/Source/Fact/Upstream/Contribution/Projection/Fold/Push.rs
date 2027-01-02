//! # Fact::Upstream::Contribution::Projection::Fold::Push: one typed finding row
//!
//! ## Contract
//!
//! - `Fn(&mut Vec<Finding>, &str, &str, String, Option<String>)`: appends one
//!   `Finding` with severity, code, message and optional subject.
//!
//! ## Limits
//!
//! - Appends only; deduplication and filtering belong to the caller.

pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(
	Findings: &mut Vec<Finding>,

	Severity: &str,

	Code: &str,

	Message: String,

	Subject: Option<String>,
) {
	Findings.push(Finding {
		Severity: Severity.to_string(),

		Code: Code.to_string(),

		Message,

		Subject,
	});
}

use super::super::super::ConfigurationModel::Finding;
