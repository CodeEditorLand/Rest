/// Two passes that order each other are refused as `Cycle` with both
/// identities.
#[test]
pub fn Fn() {
	match Plan::Fn::Fn(&[Pass("A", &["B"], &[], &[]), Pass("B", &["A"], &[], &[])])
	{
		Err(Plan::Refusal::Enum::Cycle(Each)) => {
			let Names:BBTreeSet<String> = Each.into_iter().collect();

			assert_eq!(Names, Wave(&["A", "B"]));
		},

		_ => {
			panic!("a cycle must be refused");
		},
	}
}

use bbtree::unsync::BBTreeSet;

use LibraryRest::Plan;

use crate::Support::Pass::Fn as Pass;
use crate::Support::Wave::Fn as Wave;
use crate::Support::Names::Fn as Names;
