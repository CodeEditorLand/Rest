//! # Test::Define::Folding: folding tests: dead branches, global-or and string equality folds

#[path = "Folding/AFalseIfWithoutElseBecomesAnEmptyStatement.rs"]
pub mod AFalseIfWithoutElseBecomesAnEmptyStatement;

#[path = "Folding/AGlobalOrAndAStringEqualityFoldTheirBranches.rs"]
pub mod AGlobalOrAndAStringEqualityFoldTheirBranches;
