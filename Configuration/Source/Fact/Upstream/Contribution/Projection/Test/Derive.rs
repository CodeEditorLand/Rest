//! # Fact::Upstream::Contribution::Projection::Test::Derive: projection fold, classification and findings tests
//!
//! ## Contract
//!
//! - Declares the leaves:
//!   `Folds_All_Contribution_Categories_And_Route_Metadata`,
//!   `Derives_Relay_Handler_Key_And_Source_Owner_Fallbacks`,
//!   `Reports_Unresolved_References_As_Warnings`,
//!   `Classifies_Commands_From_Typed_Rows_Without_Hand_Lists`,
//!   `Refuses_Native_Commands_Without_Handler_Keys`,
//!   `Validation_Finds_Missing_Catalog_Ids_And_Empty_Classifications` and
//!   `Classifies_Contributes_Sections_And_Gates_Unknown_Or_Mismatched_Rows`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one test.

pub mod Classifies_Commands_From_Typed_Rows_Without_Hand_Lists;

pub mod Classifies_Contributes_Sections_And_Gates_Unknown_Or_Mismatched_Rows;

pub mod Derives_Relay_Handler_Key_And_Source_Owner_Fallbacks;

pub mod Folds_All_Contribution_Categories_And_Route_Metadata;

pub mod Refuses_Native_Commands_Without_Handler_Keys;

pub mod Reports_Unresolved_References_As_Warnings;

pub mod Validation_Finds_Missing_Catalog_Ids_And_Empty_Classifications;
