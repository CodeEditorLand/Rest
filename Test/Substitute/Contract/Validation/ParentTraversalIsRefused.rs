use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;

/// A module identity traversing above the root is refused.
#[test]
pub fn Fn() {
	assert_eq!(
		Reason(&Contract("vs/../../outside.js", "vs/platform/Other.js")),
		"a module identity must not traverse above its root"
	);
}
