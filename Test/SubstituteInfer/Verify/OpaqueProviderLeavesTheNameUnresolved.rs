use LibraryRest::Substitute;

use crate::Support::Surface::Fn as Surface;
use crate::Support::Set::Fn as Set;
use crate::Support::Electron::Fn as Electron;

/// An open provider surface leaves a missing name `Unresolved`.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Infer::Verify::Fn(
			&Electron(),
			&Surface("export class ElectronIPCMainProcessService {}\n"),
			&Surface("export * from \"./m.js\";\n")
		),
		vec![Substitute::Infer::Gap::Struct {
			Side:"Provider",

			Name:"TauriMainProcessService".to_string(),

			Resolution:Substitute::Infer::Resolution::Enum::Unresolved,
		}],
		"an open surface cannot prove a name absent, but it does not \
		 establish it"
	);
}
