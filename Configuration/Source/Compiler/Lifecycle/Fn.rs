//! # Compiler::Lifecycle::Fn: create a compiler
//!
//! ## Contract
//!
//! - `Fn(Config) -> Struct`: builds a compiler with zeroed totals over a fresh
//!   `Hosted::Time::System_Clock`.
//! - `With_Clock(Config, Clock) -> Struct`: builds a compiler over an injected
//!   `Hosted::Time::Clock`.
//!
//! ## Limits
//!
//! - It shares the metric behind an `Arc<Mutex<...>>` with the callers.

impl Struct {
	/// Create a compiler with the given options.
	pub fn Fn(Config:Configuration::Request::Compiler::Struct) -> Self {
		Self::With_Clock(
			Config,
			Arc::new(Hosted::Time::System_Clock::New()),
		)
	}

	/// Create a compiler with the given options and monotonic clock.
	pub fn With_Clock(
		Config:Configuration::Request::Compiler::Struct,

		Clock:Arc<dyn Hosted::Time::Clock>,
	) -> Self {
		Self {
			Config,
			Metric:Arc::new(Mutex::new(Metric::Struct::default())),
			Clock,
		}
	}
}

use std::sync::{Arc, Mutex};

use crate::Configuration;
use super::super::{Metric, Struct};
