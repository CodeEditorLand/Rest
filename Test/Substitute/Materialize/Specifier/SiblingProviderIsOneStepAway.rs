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

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
