//! # CLI::Run::Service::Provider::Quote: single-quote one shell value
//!
//! ## Contract
//!
//! - `Fn(&str) -> String`: single-quotes one shell value, escaping embedded
//!   single quotes as `'\''`.
//!
//! ## Limits
//!
//! - POSIX shell quoting only.

/// Single-quote one shell value.
pub(super) fn Fn(Value:&str) -> String {

	format!("'{}'", Value.replace('\'', "'\\''"))
}
