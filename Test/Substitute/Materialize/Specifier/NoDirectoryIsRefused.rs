use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;

/// An original module with no directory yields `None`.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Materialize::Specifier::Fn(
			"mainProcessService.js",
			"vs/platform/ipc/TauriMainProcessService.js",
		),
		None
	);
}
