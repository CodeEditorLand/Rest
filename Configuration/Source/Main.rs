//! # Rest: the binary entry point
//!
//! ## Contract
//!
//! - `main() -> ()`: registers Rest's reducer ids, brings up the shared
//!   telemetry pipe for `Tier::TelemetryTier::Rest`, parses the verb surface with
//!   `CLI::Parser::Root::ParserRootRow::parse` and dispatches through
//!   `CLI::Run::Fn::Fn` (which initializes the memory-aware global Rayon pool).
//! - `MUST` print a dispatch error to standard error and exit with status 1
//!   (mechanism: `match` + `process::exit`).
//! - `MUST` exit zero when dispatch succeeds (mechanism: `Ok(())` arm).
//! - `MUST NOT` keep a second verb table, mode detection or dispatcher.
//!
//! ## Limits
//!
//! - Holds no command table of its own; parsing lives in `CLI::Parser::Root`
//!   and `CLI::Parser::Verb`, dispatch in `CLI::Run`.
//! - Telemetry initialization is owned by `Common::Telemetry::Initialize`.
//!
//! Because: the binary cannot drift from the command surface if every verb is
//! matched beside the module that names it.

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

/// Bring up telemetry, register reducer ids and dispatch the CLI; exit 1 on
/// error.
#[tokio::main]
async fn main() {
	// Bind Rest's own reducer ids so `Store::Flow::Reducer::Run` can dispatch
	// them.
	LibraryRest::Reducer::Register::Fn();

	// [Boot] [Telemetry] Bring up the shared OTLP telemetry pipe.
	// A no-op in release builds and when `Capture=false`.
	Common::Telemetry::Initialize::Fn(
		Common::Telemetry::Tier::TelemetryTier::Rest,
	)
	.await;

	match CLI::Run::Fn::Fn(CLI::Parser::Root::ParserRootRow::parse().Verb).await
	{
		Ok(()) => {},

		Err(Cause) => {
			eprintln!("Error: {}", Cause);

			std::process::exit(1);
		},
	}
}

use clap::Parser;
use LibraryRest::CLI;
