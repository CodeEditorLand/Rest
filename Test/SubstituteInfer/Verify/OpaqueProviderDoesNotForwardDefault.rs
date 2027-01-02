//! # Test::SubstituteInfer::Verify::OpaqueProviderDoesNotForwardDefault: an open provider surface reports the required name `Unresolved` and the default `Absent`

/// An open provider surface reports the required name `Unresolved` and the
/// default `Absent`.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Infer::Verify::Fn(
			&Substitute::Contract::Service::SharedProcessService::Fn(),
			&Surface("export class SharedProcessService {}\n"),
			&Surface("export * from \"./m.js\";\n"),
		),
		vec![
			Substitute::Infer::Gap::InferGap {
				Side: "Provider",

				Name: "SharedProcessService".to_string(),

				Resolution:
					Substitute::Infer::Resolution::InferResolution::Unresolved,
			},
			Substitute::Infer::Gap::InferGap {
				Side: "Provider",

				Name: "default".to_string(),

				Resolution:
					Substitute::Infer::Resolution::InferResolution::Absent,
			},
		],
		"`export *` never forwards the default export"
	);
}

use LibraryRest::Substitute;

use crate::Support::{
	Electron::Fn as Electron,
	Set::Fn as Set,
	Surface::Fn as Surface,
};
