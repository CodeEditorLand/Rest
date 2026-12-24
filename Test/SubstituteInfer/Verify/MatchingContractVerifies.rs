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

use crate::Support::Surface::Fn as Surface;
use crate::Support::Set::Fn as Set;
use crate::Support::Electron::Fn as Electron;
