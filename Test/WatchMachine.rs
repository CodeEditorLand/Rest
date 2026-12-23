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
//!   `Result`); in particular `Classified --Realize-->` and `Watching --Apply-->`
//!   are refused.
//! - `applying_is_only_reachable_after_realize`: every row whose `To` is
//!   `Applying` has `From` `Realizing` and event `Realized`; no row jumps from
//!   `Classified` or `Compiling` straight to `Applying`.
//! - `failure_enters_backoff_and_resumes_watching`: `Fail` from `Compiling`,
//!   `Realizing` or `Applying` enters `Failed`, `Retry` backs off to `Backoff`
//!   and `Resume` returns to `Watching`.
//! - `every_row_is_guarded_and_states_are_derived`: every row passes
//!   `Store::Machine::Validate` (non-empty guard) and `States()` is the sorted
//!   deduplicated state set.
//! - `deterministic_replay_produces_the_same_trace`: replaying one scripted
//!   event sequence twice yields the same state trace and `Rows()` is stable.
//! - `MUST` use the declared rows through `Advance` and `States`, not a mock:
//!   a dropped row or a changed `To` fails the probes (mechanism:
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

use std::path::Path;

use LibraryRest::CLI::Run::Watch::Machine;

/// Advance once and expect the declared next state.
fn Step(From:&str, Event:&str, To:&str) {
	let Next = Machine::Advance(From, Event)
		.unwrap_or_else(|Fault| panic!("{From} --{Event}--> refused: {Fault}"));

	assert_eq!(
		Next, To,
		"{From} --{Event}--> must land on {To}, not {Next}"
	);
}

/// Replay a scripted event sequence from `Idle`, returning every state seen.
fn Replay(Events:&[&str]) -> Vec<String> {
	let mut State = String::from("Idle");

	let mut Trace = vec![State.clone()];

	for Event in Events {
		State = Machine::Advance(&State, Event)
			.unwrap_or_else(|Fault| panic!("{State} --{Event}--> refused: {Fault}"));

		Trace.push(State.clone());
	}

	Trace
}

#[test]
fn legal_transitions_follow_the_pipeline() {
	Step("Idle", "Start", "Watching");

	Step("Watching", "Change", "Classified");

	Step("Classified", "Compile", "Compiling");

	Step("Compiling", "Compiled", "Realizing");

	Step("Realizing", "Realized", "Applying");

	Step("Applying", "Applied", "Watching");

	Step("Classified", "Ignore", "Watching");

	Step("Watching", "Stop", "Idle");
}

#[test]
fn illegal_transitions_are_refused_by_name() {
	let Refused = [
		("Watching", "Apply"),

		("Watching", "Realize"),

		("Classified", "Realize"),

		("Classified", "Compiled"),

		("Compiling", "Applied"),

		("Idle", "Change"),

		("Backoff", "Change"),

		("Failed", "Resume"),

		("Applying", "Compile"),
	];

	for (From, Event) in Refused {
		let Fault = Machine::Advance(From, Event)
			.expect_err("an undeclared transition is refused");

		assert!(
			Fault.contains(Machine::Name)
				&& Fault.contains(From)
				&& Fault.contains(Event),
			"the refusal names machine, state and event: {Fault}"
		);
	}
}

#[test]
fn applying_is_only_reachable_after_realize() {
	for Row in Machine::Rows() {
		if Row.To == "Applying" {
			assert_eq!(
				(Row.From.as_str(), Row.Event.as_str()),
				("Realizing", "Realized"),
				"only Realizing --Realized--> may enter Applying"
			);
		}

		assert_ne!(
			(Row.From.as_str(), Row.To.as_str()),
			("Classified", "Applying"),
			"a classified change cannot skip compile and realize"
		);

		assert_ne!(
			(Row.From.as_str(), Row.To.as_str()),
			("Compiling", "Applying"),
			"a compiled change cannot skip realize"
		);
	}

	assert!(Machine::Advance("Classified", "Realize").is_err());

	assert!(Machine::Advance("Compiling", "Realize").is_err());
}

#[test]
fn failure_enters_backoff_and_resumes_watching() {
	for From in ["Compiling", "Realizing", "Applying"] {
		Step(From, "Fail", "Failed");
	}

	Step("Failed", "Retry", "Backoff");

	Step("Backoff", "Resume", "Watching");
}

#[test]
fn every_row_is_guarded_and_states_are_derived() {
	for Row in Machine::Rows() {
		assert!(
			!Row.Guard.is_empty(),
			"{} has no guard",
			Row.Key()
		);

		assert!(
			Store::Machine::Validate(Path::new(""), &Row).is_ok(),
			"{} fails validation",
			Row.Key()
		);

		assert_eq!(Row.Machine, Machine::Name);

		assert!(
			Machine::States().contains(&Row.From)
				&& Machine::States().contains(&Row.To),
			"{} names a state outside States()",
			Row.Key()
		);
	}

	let Expected:Vec<String> = [
		"Applying",
		"Backoff",
		"Classified",
		"Compiling",
		"Failed",
		"Idle",
		"Realizing",
		"Watching",
	]
	.iter()
	.map(|Each| Each.to_string())
	.collect();

	assert_eq!(Machine::States(), Expected);
}

#[test]
fn deterministic_replay_produces_the_same_trace() {
	let Script = [
		"Start",
		"Change",
		"Compile",
		"Compiled",
		"Realized",
		"Applied",
		"Change",
		"Compile",
		"Fail",
		"Retry",
		"Resume",
		"Change",
		"Ignore",
		"Stop",
	];

	let Expected = vec![
		"Idle", "Watching", "Classified", "Compiling", "Realizing", "Applying",
		"Watching", "Classified", "Compiling", "Failed", "Backoff", "Watching",
		"Classified", "Watching", "Idle",
	];

	let First = Replay(&Script);

	let Second = Replay(&Script);

	assert_eq!(First, Expected);

	assert_eq!(First, Second, "the same events must yield the same trace");

	assert_eq!(Machine::Rows(), Machine::Rows(), "Rows() is stable");
}
