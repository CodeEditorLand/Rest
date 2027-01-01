//! # Test::Substitute: one contract, one deterministic module
//!
//! ## Contract
//!
//! - `Materialize::Specifier::Fn(<OriginalModule>, <ProviderModule>) ->
//!   Option<String>`: returns the relative specifier for a sibling provider
//!   (`./TauriMainProcessService.js`), climbs out for a cross-tree provider,
//!   normalises backslashes, and returns `None` for a module with no directory
//!   or a provider outside the root.
//! - `Materialize::Fn(<Type::Substitution::TypeSubstitution>) ->
//!   Type::Materialization::TypeMaterialization`: a renamed binding is forwarded as an alias,
//!   a same-name binding is forwarded bare, and `IncludeDefault` adds a
//!   `default` re-export.
//! - Refuses an empty original module, no exports, an absolute or volume module
//!   identity, a parent traversal, a self-substitution and a duplicate original
//!   export name, each matched to its exact reason (mechanism:
//!   `Type::Materialization::TypeMaterialization::Refused { Reason }`).
//! - `SameInputSameBytes`: materialising the ten-contract registry twice
//!   produces identical results; seven export-surface contracts materialise and
//!   the three registration-surface contracts refuse (mechanism: `assert_eq!`).
//! - `EveryMovedContractKeepsItsPlacement`: the five export-surface contracts
//!   that move keep their expected specifier.
//! - `ContractsAreCheckedAgainstThePinnedSource`:
//!   `Contract::Registry::Witness::Fn` over the pinned Editor finds every
//!   contract's original module, including both retargeted workbench update
//!   modules.
//! - `RealisedContractsAreTheMountainBackedFour`:
//!   `Contract::Registry::Realised::Fn` returns the telemetry, both update and
//!   gallery contracts.
//! - `InstallWritesProvidersAndReplacesOnce`: `Substitute::Install` places the
//!   three provider modules over the four realised contracts, copies the
//!   upstream gallery module beside its provider, writes the re-exports and is
//!   idempotent on a second run.
//! - `ContractsAreSelectableByServiceToken`:
//!   `Contract::Registry::ForService::Fn` returns both `searchService`
//!   contracts, one per `Type::Surface::TypeSurfaceEnum`, and an unknown token returns an
//!   empty vector.
//! - `MUST` compare each specifier and re-export byte for byte and match each
//!   refusal to its reason (mechanism: exact string and `Reason` assertions).
//!
//! ## Limits
//!
//! - The expected re-export strings are fixed literals in this file, not
//!   recomputed from `Substitute`; they are not a live differential against
//!   another implementation.
//! - Tests the declared registry and the mutation cases constructed here; it
//!   does not exercise `Apply` writing a module or `Infer` reading one.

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

#[path = "Substitute/Support.rs"]
pub mod Support;
#[path = "Substitute/Materialize.rs"]
pub mod Materialize;
#[path = "Substitute/Contract.rs"]
pub mod Contract;
#[path = "Substitute/Install.rs"]
pub mod Install;
