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
			Substitute::Infer::Gap::Struct {
				Side:"Provider",

				Name:"SharedProcessService".to_string(),

				Resolution:Substitute::Infer::Resolution::Enum::Unresolved,
			},
			Substitute::Infer::Gap::Struct {
				Side:"Provider",

				Name:"default".to_string(),

				Resolution:Substitute::Infer::Resolution::Enum::Absent,
			},
		],
		"`export *` never forwards the default export"
	);
}

use LibraryRest::Substitute;

use crate::Support::Surface::Fn as Surface;
use crate::Support::Set::Fn as Set;
use crate::Support::Electron::Fn as Electron;
