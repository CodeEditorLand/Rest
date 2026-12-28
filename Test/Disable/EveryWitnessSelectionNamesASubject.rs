/// Every witness selection carries a non-empty capability or contribution
/// subject name.
#[test]
pub fn Fn() {

	for Each in Witness() {
		match Each.Subject {
			Disable::Subject::Enum::Capability(Name) => {
				assert!(!Name.is_empty());
			},

			Disable::Subject::Enum::Contribution(Name) => {
				assert!(!Name.is_empty());
			},
		}
	}
}

use LibraryRest::Disable;

use crate::Support::Witness::Fn as Witness;
