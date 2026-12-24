//! # Test::SubstituteSelect: a contract owns one module, by name
//!
//! ## Contract
//!
//! - `Substitute::Select::Fn(<Contracts>, <Module>) -> Selection`: an exact
//!   module identity, an emitted path ending in the contract's module, a
//!   backslash path and a leading `./` each select `Selection::One` with the
//!   expected identity.
//! - Refuses a substring match: `otherMainProcessService.js` and an unrelated
//!   module select `Selection::None` (mechanism: segment-boundary match).
//! - Refuses an ambiguity resolved by order: two contracts naming one module
//!   select `Selection::Ambiguous { Identities }` listing both identities
//!   (mechanism: `match` on the match count).
//! - `MUST` normalise backslashes and a leading `./` before comparison
//!   (mechanism: `Selection::One` assertions).
//!
//! ## Limits
//!
//! - Tests selection against the declared registry plus one synthetic second
//!   contract; `Select::ForServices` is not exercised here.
//! - Does not test a contract whose `OriginalModule` is absent from the
//!   registry.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "SubstituteSelect/Support.rs"]
pub mod Support;
#[path = "SubstituteSelect/ExactIdentityIsSelected.rs"]
pub mod ExactIdentityIsSelected;
#[path = "SubstituteSelect/EmittedPathIsSelectedByItsTail.rs"]
pub mod EmittedPathIsSelectedByItsTail;
#[path = "SubstituteSelect/BackslashPathIsSelected.rs"]
pub mod BackslashPathIsSelected;
#[path = "SubstituteSelect/LeadingDotSlashIsIgnored.rs"]
pub mod LeadingDotSlashIsIgnored;
#[path = "SubstituteSelect/SimilarSuffixIsNotASelection.rs"]
pub mod SimilarSuffixIsNotASelection;
#[path = "SubstituteSelect/UnrelatedModuleIsNotASelection.rs"]
pub mod UnrelatedModuleIsNotASelection;
#[path = "SubstituteSelect/TwoContractsForOneModuleAreAmbiguous.rs"]
pub mod TwoContractsForOneModuleAreAmbiguous;
