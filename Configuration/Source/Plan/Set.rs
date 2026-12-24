//! # Plan::Set: a set of identities or resources

use bbtree::unsync::BBTreeSet;

use super::ID::Type as ID;

/// A set of identities or resources.
pub type Type = BBTreeSet<ID>;
