/// Replacing a module with itself is refused.
#[test]
pub fn Fn() {
	assert_eq!(
		Reason(&Contract("vs/platform/service.js", "vs/platform/service.js")),
		"a substitution must replace one module with another"
	);
}

use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;
