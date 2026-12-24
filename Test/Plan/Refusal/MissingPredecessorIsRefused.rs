use bbtree::unsync::BBTreeSet;

use LibraryRest::Plan;

use crate::Support::Pass::Fn as Pass;
use crate::Support::Wave::Fn as Wave;
use crate::Support::Names::Fn as Names;

/// A pass naming an undeclared predecessor is refused with both identities.
#[test]
pub fn Fn() {
	assert_eq!(
		Plan::Fn::Fn(&[Pass("A", &["Ghost"], &[], &[])]),
		Err(Plan::Refusal::Enum::MissingPredecessor {
			Pass:"A".to_string(),

			Predecessor:"Ghost".to_string(),
		})
	);
}
