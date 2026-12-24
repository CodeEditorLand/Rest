/// Every registry contract has a non-empty `Service` token.
#[test]
pub fn Fn() {
	for Each in Substitute::Contract::Registry::Registry::Fn() {
		assert!(!Each.Service.is_empty(), "{}", Each.Identity);
	}
}

use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;
