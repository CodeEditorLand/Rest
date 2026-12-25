//! # Test::WatchMachine: the declared Watch pipeline state machine
//!
//! ## Contract
//!
//! - `legal_transitions_follow_the_pipeline`: `Idle --Start--> Watching
//!   --Change--> Classified --Compile--> Compiling --Compiled--> Realizing
//!   --Realized--> Applying --Applied--> Watching`, plus `Ignore` back to
//!   `Watching` and `Stop` to `Idle`, each advance returning the declared `To`
//!   state.
//! - `illegal_transitions_are_refused_by_name`: an event with no row from the
//!   current state is refused by machine, state and event name (mechanism:
//!   `Result`); in particular `Classified --Realize-->` and `Watching
//!   --Apply-->` are refused.
//! - `applying_is_only_reachable_after_realize`: every row whose `To` is
//!   `Applying` has `From` `Realizing` and event `Realized`; no row jumps from
//!   `Classified` or `Compiling` straight to `Applying`.
//! - `failure_enters_backoff_and_resumes_watching`: `Fail` from `Compiling`,
//!   `Realizing` or `Applying` enters `Failed`, `Retry` backs off to `Backoff`
//!   and `Resume` returns to `Watching`.
//! - `every_row_is_guarded_and_states_are_derived`: every row passes
//!   `Store::Lifecycle::Machine::Validate` (non-empty guard) and `States()` is
//!   the sorted deduplicated state set.
//! - `deterministic_replay_produces_the_same_trace`: replaying one scripted
//!   event sequence twice yields the same state trace and `Rows()` is stable.
//! - `MUST` use the declared rows through `Advance` and `States`, not a mock: a
//!   dropped row or a changed `To` fails the probes (mechanism:
//!   `Machine::Advance` and `Machine::States`).
//!
//! ## Limits
//!
//! - Declaration only: the live watcher (`Live.rs`) is not driven through this
//!   machine and no file event, timer or store is exercised.
//! - The replay is a pure script of events; it does not prove liveness of the
//!   loop.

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

#[path = "WatchMachine/Support.rs"]
pub mod Support;
#[path = "WatchMachine/LegalTransitionsFollowThePipeline.rs"]
pub mod LegalTransitionsFollowThePipeline;
#[path = "WatchMachine/IllegalTransitionsAreRefusedByName.rs"]
pub mod IllegalTransitionsAreRefusedByName;
#[path = "WatchMachine/ApplyingIsOnlyReachableAfterRealize.rs"]
pub mod ApplyingIsOnlyReachableAfterRealize;
#[path = "WatchMachine/FailureEntersBackoffAndResumesWatching.rs"]
pub mod FailureEntersBackoffAndResumesWatching;
#[path = "WatchMachine/EveryRowIsGuardedAndStatesAreDerived.rs"]
pub mod EveryRowIsGuardedAndStatesAreDerived;
#[path = "WatchMachine/DeterministicReplayProducesTheSameTrace.rs"]
pub mod DeterministicReplayProducesTheSameTrace;
