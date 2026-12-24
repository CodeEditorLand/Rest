//! # Compiler::Lifecycle::Fn: create a compiler
//!
//! ## Contract
//!
//! - `Fn(Config) -> Struct`: builds a compiler with zeroed totals.
//!
//! ## Limits
//!
//! - It shares the metric behind an `Arc<Mutex<...>>` with the callers.

use std::sync::{Arc, Mutex};

use crate::Configuration;

use super::super::Metric;
use super::super::Struct;

impl Struct {
	/// Create a compiler with the given options.
	pub fn Fn(Config:Configuration::Request::Compiler::Struct) -> Self {
		Self { Config, Metric:Arc::new(Mutex::new(Metric::Struct::default())) }
	}
}
