//! # Plan::Set: a set of identities or resources

/// A set of identities or resources.
pub type Type = BBTreeSet<ID>;

use bbtree::unsync::BBTreeSet;

use super::ID::Type as ID;
