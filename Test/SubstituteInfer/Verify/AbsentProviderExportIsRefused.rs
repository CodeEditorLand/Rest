//! # Test::SubstituteInfer::Verify::AbsentProviderExportIsRefused: a provider missing the required name yields an `Absent` gap on `Provider`

/// A provider missing the required name yields an `Absent` gap on `Provider`.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Infer::Verify::Fn(
			&Electron(),
			&Surface("export class ElectronIPCMainProcessService {}\n"),
			&Surface("export class SomethingElse {}\n")
		),
		vec![Substitute::Infer::Gap::InferGap {
			Side: "Provider",

			Name: "TauriMainProcessService".to_string(),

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
