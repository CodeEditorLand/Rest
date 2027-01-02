//! # Test::SubstituteInfer::Verify::OpaqueProviderLeavesTheNameUnresolved: an open provider surface leaves a missing name `Unresolved`

/// An open provider surface leaves a missing name `Unresolved`.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Infer::Verify::Fn(
			&Electron(),
			&Surface("export class ElectronIPCMainProcessService {}\n"),
			&Surface("export * from \"./m.js\";\n")
		),
		vec![Substitute::Infer::Gap::InferGap {
			Side: "Provider",

			Name: "TauriMainProcessService".to_string(),

			Resolution:
				Substitute::Infer::Resolution::InferResolution::Unresolved,
		}],
		"an open surface cannot prove a name absent, but it does not \
		 establish it"
	);
}

use LibraryRest::Substitute;

use crate::Support::{
	Electron::Fn as Electron,
	Set::Fn as Set,
	Surface::Fn as Surface,
};
