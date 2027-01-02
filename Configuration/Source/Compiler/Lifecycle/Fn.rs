//! # Compiler::Lifecycle::Fn: create a compiler
//!
//! ## Contract
//!
//! - `Fn(Config) -> Struct`: builds a compiler with zeroed totals over a fresh
//!   `Hosted::Time::System_Clock::System_Clock`.
//! - `With_Clock(Config, Clock) -> Struct`: builds a compiler over an injected
//!   `Hosted::Time::Clock::Clock`.
//!
//! ## Limits
//!
//! - It shares the metric behind an `Arc<Mutex<...>>` with the callers.

impl RestCompiler {
	/// Create a compiler with the given options.
	pub fn Fn(
		Config: Configuration::Request::Compiler::RequestCompilerRow,
	) -> Self {
		Self::With_Clock(Config, Arc::new(Hosted::Time::System_Clock::System_Clock::New()))
	}

	/// Create a compiler with the given options and monotonic clock.
	pub fn With_Clock(
		Config: Configuration::Request::Compiler::RequestCompilerRow,

		Clock: Arc<dyn Hosted::Time::Clock::Clock>,
	) -> Self {
		Self {
			Config,

			Metric: Arc::new(Mutex::new(Metric::CompilerMetric::default())),

			Clock,
		}
	}
}

use std::sync::{Arc, Mutex};

use crate::Configuration;
use super::super::{Metric, RestCompiler};
