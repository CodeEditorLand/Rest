//! # Test::SubstituteInfer::Verify::MatchingContractVerifies: a contract whose names exist on both sides yields no gaps

/// A contract whose names exist on both sides yields no gaps.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Infer::Verify::Fn(
			&Electron(),
			&Surface("export class ElectronIPCMainProcessService {}\n"),
			&Surface("export class TauriMainProcessService {}\n")
		),
		Vec::new()
	);
}

use LibraryRest::Substitute;

use crate::Support::{
	Electron::Fn as Electron,
	Set::Fn as Set,
	Surface::Fn as Surface,
};
