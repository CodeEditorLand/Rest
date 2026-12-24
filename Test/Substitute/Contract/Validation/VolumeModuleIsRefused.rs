/// A module identity naming a filesystem volume is refused.
#[test]
pub fn Fn() {
	assert_eq!(
		Reason(&Contract(
			"C:\\vs\\platform\\service.js",
			"vs/platform/Other.js"
		)),
		"a module identity must not name a filesystem volume"
	);
}

use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;
