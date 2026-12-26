//! # NLS::Replace::Format::Number_Text: a number as JavaScript renders it
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> Option<String>`: a number as JavaScript's `String(value)`
//!   renders it, when Rust's shortest decimal rendering agrees; `None` for
//!   exponent-notation magnitudes.
//!
//! ## Limits
//!
//! - `NaN`, `Infinity` and `0` are rendered specially; magnitudes outside
//!   `1e-6..1e21` fall back to the run-time formatter.

/// A number as JavaScript's `String(value)` renders it, when Rust's shortest
/// decimal rendering agrees; `None` for exponent-notation magnitudes, which
/// fall back to the run-time formatter.
pub(crate) fn Fn(Value:f64) -> Option<String> {

	if Value.is_nan() {
		return Some("NaN".to_string());
	}

	if Value.is_infinite() {
		return Some(
			match Value.is_sign_negative() {
				true => "-Infinity",

				false => "Infinity",
			}
			.to_string(),
		);
	}

	if Value == 0.0 {
		return Some("0".to_string());
	}

	let Abs = Value.abs();

	if Abs >= 1e21 || Abs < 1e-6 {
		return None;
	}

	Some(Value.to_string())
}
