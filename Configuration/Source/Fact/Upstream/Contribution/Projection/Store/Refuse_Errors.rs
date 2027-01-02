//! # Fact::Upstream::Contribution::Projection::Store::Refuse_Errors: refuse a model with error findings
//!
//! ## Contract
//!
//! - `Fn(&Model::Struct) -> Result<(), String>`: returns the first `Error`
//!   finding as `Err`, naming its code and message; a model with only warnings
//!   passes.
//!
//! ## Limits
//!
//! - Reports the first error only; warning findings never fail the stage.

pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(
	Model: &Model::Struct,
) -> Result<(), String> {
	if let Some(Error) =
		Model.Findings.iter().find(|Each| Each.Severity == "Error")
	{
		return Err(format!(
			"contribution projection finding {}: {}",
			Error.Code, Error.Message
		));
	}

	Ok(())
}

use super::super::Model;
