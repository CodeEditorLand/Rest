//! # Test::Define::Rewriting: rewriting tests: product service reads, negated/global rules, shadowed locals and imports

#[path = "Rewriting/ABareProductServiceReadBecomesItsLiteral.rs"]
pub mod ABareProductServiceReadBecomesItsLiteral;

#[path = "Rewriting/AGlobalRuleFoldsANegatedBranchAndAShadowedLocalStays.rs"]
pub mod AGlobalRuleFoldsANegatedBranchAndAShadowedLocalStays;

#[path = "Rewriting/AShadowedLocalIsNotRewritten.rs"]
pub mod AShadowedLocalIsNotRewritten;

#[path = "Rewriting/AThisProductServiceReadBecomesItsLiteral.rs"]
pub mod AThisProductServiceReadBecomesItsLiteral;

#[path = "Rewriting/AnExportSpecifierKeepsTheImport.rs"]
pub mod AnExportSpecifierKeepsTheImport;

#[path = "Rewriting/AnImportedExportBecomesItsLiteralAndTheDeadBranchIsDropped.rs"]
pub mod AnImportedExportBecomesItsLiteralAndTheDeadBranchIsDropped;

#[path = "Rewriting/AnObjectShorthandBecomesAKeyedProperty.rs"]
pub mod AnObjectShorthandBecomesAKeyedProperty;
