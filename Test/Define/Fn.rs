//! # Test::Define::Fn: define pass tests: modules without rule names and repeated runs stay untouched

#[path = "Fn/AModuleNoRuleNamesIsUntouched.rs"]
pub mod AModuleNoRuleNamesIsUntouched;

#[path = "Fn/ASecondRunIsANoOp.rs"]
pub mod ASecondRunIsANoOp;
