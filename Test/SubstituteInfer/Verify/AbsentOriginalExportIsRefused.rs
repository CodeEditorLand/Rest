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
		vec![Substitute::Infer::Gap::Struct {
			Side:"Original",

			Name:"ElectronIPCMainProcessService".to_string(),

			Resolution:Substitute::Infer::Resolution::Enum::Absent,
		}]
	);
}

use LibraryRest::Substitute;

use crate::Support::Surface::Fn as Surface;
use crate::Support::Set::Fn as Set;
use crate::Support::Electron::Fn as Electron;
