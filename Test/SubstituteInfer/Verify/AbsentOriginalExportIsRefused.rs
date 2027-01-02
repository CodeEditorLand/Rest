//! # Test::SubstituteInfer::Verify::AbsentOriginalExportIsRefused: an original module missing the required name yields an `Absent` gap on `Original`

/// An original module missing the required name yields an `Absent` gap on
/// `Original`.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Infer::Verify::Fn(
			&Electron(),
			&Surface("export class Renamed {}\n"),
			&Surface("export class TauriMainProcessService {}\n")
		),
		vec![Substitute::Infer::Gap::InferGap {
			Side: "Original",

			Name: "ElectronIPCMainProcessService".to_string(),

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
