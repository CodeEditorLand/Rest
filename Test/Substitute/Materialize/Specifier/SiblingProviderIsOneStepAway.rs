use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;

/// A sibling provider yields a `./` specifier.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Materialize::Specifier::Fn(
			"vs/platform/ipc/electron-browser/mainProcessService.js",
			"vs/platform/ipc/electron-browser/TauriMainProcessService.js",
		),
		Some("./TauriMainProcessService.js".to_string())
	);
}
