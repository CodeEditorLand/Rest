//! # Test::Disable::EveryWitnessModuleIsDisabled: every module named by the witness selections is disabled to the inert body

/// Every module named by the witness selections is disabled to the inert body.
#[test]
pub fn Fn() {
	for Each in Witness() {
		let Module = format!("Target/Static/Application/vs/{}", Each.Module);

		assert_eq!(
			Disable::Fn::Fn(
				&Witness(),
				&Module,
				"export function register() {}\n"
			),
			Disable::Outcome::DisableOutcomeEnum::Disabled(
				Disable::Body::Const.to_string()
			),
			"{}",
			Each.Module
		);
	}
}

use LibraryRest::Disable;

use crate::Support::Witness::Fn as Witness;
