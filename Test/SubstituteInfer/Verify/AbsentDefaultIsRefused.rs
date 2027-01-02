//! # Test::SubstituteInfer::Verify::AbsentDefaultIsRefused: a provider missing the required default yields an `Absent` `default` gap

/// A provider missing the required default yields an `Absent` `default` gap.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Infer::Verify::Fn(
			&Substitute::Contract::Service::SharedProcessService::Fn(),
			&Surface("export class SharedProcessService {}\n"),
			&Surface("export class SharedProcessService {}\n"),
		),
		vec![Substitute::Infer::Gap::InferGap {
			Side: "Provider",

			Name: "default".to_string(),

			Resolution: Substitute::Infer::Resolution::InferResolution::Absent,
		}]
	);
}

use LibraryRest::Substitute;

use crate::Support::{
	Electron::Fn as Electron,
	Set::Fn as Set,
	Surface::Fn as Surface,
};
