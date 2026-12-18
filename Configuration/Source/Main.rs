//! # Rest: the binary entry point
//!
//! ## What this is
//!
//! The only executable target. It brings up the shared telemetry pipe and
//! hands the process to `CLI::Dispatch`, which is the one dispatcher.
//!
//! ## Why it exists
//!
//! The binary holds no table of its own: parsing and dispatch live beside
//! the verbs they name, so this file cannot drift from the command surface.
//!
//! ## What it refuses
//!
//! - A second dispatcher: every verb is matched in `CLI::Dispatch::Fn`.
//! - A silent failure: an error is printed to standard error and the process
//!   exits non-zero.
//! - A swallowed exit code: the dispatch result decides the status.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match,
	// House style: a decision is a `match` with named arms, never an
	// `if let`, `matches!` or `?` shortcut.
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark
)]

use Rest::CLI;

#[tokio::main]
async fn main() {
	// Bind Rest's own reducer ids so `Store::Reducer::Run` can dispatch them.
	Rest::Reducer::Register();

	// [Boot] [Telemetry] Bring up the shared dual-pipe (PostHog + OTLP).
	// A no-op in release builds and when `Capture=false`.
	Common::Telemetry::Initialize::Fn(
		Common::Telemetry::Tier::Enum::Rest,
	)
	.await;

	match CLI::Dispatch::Fn().await {
		Ok(()) => {},

		Err(Cause) => {
			eprintln!("Error: {}", Cause);

			std::process::exit(1);
		},
	}
}
