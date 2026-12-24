use bbtree::unsync::BBTreeSet;

use LibraryRest::Plan;

use crate::Support::Pass::Fn as Pass;
use crate::Support::Names::Fn as Names;

/// A wave, as a set of identities.
pub fn Fn(Each:&[impl AsRef<str>]) -> BBTreeSet<String> {
	Each.iter().map(|Each| Each.as_ref().to_string()).collect()
}
