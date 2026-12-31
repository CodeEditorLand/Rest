//! # Plan::Set: a set of identities or resources

/// A set of identities or resources.
pub type PlanSet = BBTreeSet<ID>;

use bbtree::unsync::BBTreeSet;

use super::ID::PlanIDType as ID;
