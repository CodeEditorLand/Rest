/// A renamed export is re-exported as `Provider as Original`.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Materialize::Fn(&Electron()),
		Substitute::Type::Materialization::Enum::Ok {
			Specifier:"./TauriMainProcessService.js".to_string(),

			Source:concat!(
				"export { TauriMainProcessService as \
				 ElectronIPCMainProcessService } ",
				"from \"./TauriMainProcessService.js\";\n",
			)
			.to_string(),
		}
	);
}

use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;
