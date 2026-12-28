//! # CLI::Path::Parallel::Workers: how many builds may run at once
//!
//! ## Contract
//!
//! - `Fn() -> usize`: `REST_WORKERS` when a positive integer, otherwise the
//!   machine's parallelism.
//!
//! ## Limits
//!
//! - A zero or unparseable `REST_WORKERS` falls back to `Machine`.

/// How many builds may run at once: `REST_WORKERS` when positive, otherwise
/// the machine's parallelism.
pub(super) fn Fn() -> usize {

	match std::env::var("REST_WORKERS") {
		Ok(Value) => {
			match Value.trim().parse::<usize>() {
				Ok(Count) => {
					match Count {
						0 => Machine::Fn(),

						_ => Count,
					}
				},

				Err(_) => Machine::Fn(),
			}
		},

		Err(_) => Machine::Fn(),
	}
}

use super::Machine;
