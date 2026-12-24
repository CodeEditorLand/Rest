use bbtree::unsync::BBTreeSet;

use LibraryRest::Plan;

use crate::Support::Pass::Fn as Pass;
use crate::Support::Wave::Fn as Wave;

/// A planned wave, as the same set.
pub fn Fn(Each:&[String]) -> BBTreeSet<String> { Each.iter().cloned().collect() }
