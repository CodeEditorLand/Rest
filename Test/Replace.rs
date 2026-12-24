//! # Test::Replace: a literal rewrite reports its own absence
//!
//! ## Contract
//!
//! - Suite over `Replace::Literal::Fn(<Text>, <Rules>, <Marker>)`: the four `network.js`
//!   resource paths are shortened by one segment, the marker is prepended, a
//!   second run is `Unchanged`, and a partially absent rule set reports the
//!   absent literal.
//! - `MUST` report every absent literal in `Absent(<Find>)` or
//!   `Changed.Absent`, never as applied (mechanism: `Outcome`).
//! - `MUST` derive the four rules from `Replace::Package::PackageRoot` through
//!   `Replace::Package::Rules`, so another layout produces another rule set (mechanism:
//!   `Replace::Package::Rules`).
//!
//! ## Limits
//!
//! - Uses synthetic text shaped like `network.js`; the real module is not
//!   rewritten.
//! - Does not test a rule that matches more than once, because `Replace::Literal::Fn`
//!   replaces only the first occurrence.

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

pub mod Support;
pub mod TheFourPathsAreOneSegmentShorter;
pub mod SecondRunIsUnchanged;
pub mod PartiallyAbsentRuleIsReported;
pub mod EveryLiteralAbsentIsAbsent;
pub mod UnrelatedTextIsPreserved;
pub mod RulesAreDerivedFromTheLayouts;
pub mod AnotherLayoutProducesAnotherRuleSet;
