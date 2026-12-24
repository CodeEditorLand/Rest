/// A provider missing the required default yields an `Absent` `default` gap.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Infer::Verify::Fn(
			&Substitute::Contract::Service::SharedProcessService::Fn(),
			&Surface("export class SharedProcessService {}\n"),
			&Surface("export class SharedProcessService {}\n"),
		),
		vec![Substitute::Infer::Gap::Struct {
			Side:"Provider",

			Name:"default".to_string(),

			Resolution:Substitute::Infer::Resolution::Enum::Absent,
		}]
	);
}

use LibraryRest::Substitute;

use crate::Support::Surface::Fn as Surface;
use crate::Support::Set::Fn as Set;
use crate::Support::Electron::Fn as Electron;
