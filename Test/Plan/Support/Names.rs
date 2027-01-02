//! # Test::Plan::Support::Names: a planned wave, as the same set

/// A planned wave, as the same set.
pub fn Fn(Each: &[String]) -> BBTreeSet<String> {
	Each.iter().cloned().collect()
}

use bbtree::unsync::BBTreeSet;
use LibraryRest::Plan;

use crate::Support::{Pass::Fn as Pass, Wave::Fn as Wave};
