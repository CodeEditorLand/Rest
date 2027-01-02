//! # Test::Patch::Fn: patch tests: empty edit sets, insertions at both ends, one rewritten declaration and preserved bytes

#[path = "Fn/EmptyEditSetReturnsTheSource.rs"]
pub mod EmptyEditSetReturnsTheSource;

#[path = "Fn/InsertionAtBothEnds.rs"]
pub mod InsertionAtBothEnds;

#[path = "Fn/OneDeclarationIsRewritten.rs"]
pub mod OneDeclarationIsRewritten;

#[path = "Fn/UnrelatedBytesArePreserved.rs"]
pub mod UnrelatedBytesArePreserved;
