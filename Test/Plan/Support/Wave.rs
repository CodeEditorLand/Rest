//! # Test::Plan::Support::Wave: a wave, as a set of identities

/// A wave, as a set of identities.
pub fn Fn(Each: &[impl AsRef<str>]) -> BBTreeSet<String> {
	Each.iter().map(|Each| Each.as_ref().to_string()).collect()
}

use bbtree::unsync::BBTreeSet;
use LibraryRest::Plan;

use crate::Support::{Names::Fn as Names, Pass::Fn as Pass};
