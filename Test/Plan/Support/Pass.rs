/// A pass with one resource read and one written.
pub fn Fn(
	Identity:&str,

	After:&[&str],

	Reads:&[&str],

	Writes:&[&str],
) -> Plan::Pass::Struct {
	Plan::Pass::Struct {
		After:After.iter().map(|Each| Each.to_string()).collect(),

		Identity:Identity.to_string(),

		Reads:Reads.iter().map(|Each| Each.to_string()).collect(),

		Writes:Writes.iter().map(|Each| Each.to_string()).collect(),
	}
}

use bbtree::unsync::BBTreeSet;

use LibraryRest::Plan;

use crate::Support::Wave::Fn as Wave;
use crate::Support::Names::Fn as Names;
