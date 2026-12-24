/// A same-name export is re-exported bare and the default is forwarded.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Materialize::Fn(&Shared()),
		Substitute::Type::Materialization::Enum::Ok {
			Specifier:"../../../../platform/ipc/electron-browser/\
			           CELSharedProcessService.js"
				.to_string(),

			Source:concat!(
				"export { SharedProcessService } from \
				 \"../../../../platform/ipc/electron-browser/\
				 CELSharedProcessService.js\";\n",
				"export { default } from \
				 \"../../../../platform/ipc/electron-browser/\
				 CELSharedProcessService.js\";\n",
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
