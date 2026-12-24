use LibraryRest::Realize;
use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
use crate::Support::Fn::Fn as Helper_Fn;

/// A selected service decides, not the contract's module path.
#[test]
pub fn Fn() {
	let Contracts = LibraryRest::Substitute::Contract::Registry::Registry::Fn();

	let Module = "vs/platform/ipc/electron-browser/mainProcessService.js";

	assert_eq!(
		Realize::Fn::Fn(
			Module,
			"export class ElectronIPCMainProcessService {}\n",
			&Realize::Context::Struct {
				Bundled:false,

				Configure:&LibraryRest::Configure::Witness::Fn(),

				Contracts:&Contracts,

				Defines:&[],

				Disable:&LibraryRest::Disable::Witness::Fn(),

				Drag:None,

				MapExists:false,

				Sequential:&LibraryRest::Sequential::Witness::Fn(),

				Services:&["telemetryService"],

				Skip:false,

				SkipUI:false,
			},
		),
		Realize::Outcome::Enum::NotOwned,
		"the module belongs to a service this product did not select"
	);

	let Selected = Realize::Fn::Fn(
		Module,
		"export class ElectronIPCMainProcessService {}\n",
		&Realize::Context::Struct {
			Bundled:false,

			Configure:&LibraryRest::Configure::Witness::Fn(),

			Contracts:&Contracts,

			Defines:&[],

			Disable:&LibraryRest::Disable::Witness::Fn(),

			Drag:None,

			MapExists:false,

			Sequential:&LibraryRest::Sequential::Witness::Fn(),

			Services:&["mainProcessService"],

			Skip:false,

			SkipUI:false,
		},
	);

	assert!(
		matches!(Selected, Realize::Outcome::Enum::Realized(_)),
		"the selected service is realised: {:?}",
		Selected
	);
}
