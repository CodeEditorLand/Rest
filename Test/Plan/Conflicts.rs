//! # Test::Plan::Conflicts: plan conflict tests: ordered write conflicts are allowed and unordered ones are refused

#[path = "Conflicts/OrderedWriteConflictIsAllowed.rs"]
pub mod OrderedWriteConflictIsAllowed;

#[path = "Conflicts/UnorderedWriteConflictIsRefused.rs"]
pub mod UnorderedWriteConflictIsRefused;
