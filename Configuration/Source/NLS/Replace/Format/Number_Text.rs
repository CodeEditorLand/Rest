//! # NLS::Replace::Format::Number_Text: a number as JavaScript renders it
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> Option<String>`: a number as JavaScript's `String(value)`
//!   renders it: `NaN`, `Infinity`, `-Infinity` and `0` are rendered specially,
//!   magnitudes in `1e-6..1e21` use the shortest decimal rendering, and
//!   magnitudes outside that range use JavaScript's exponent form (`1e+21`,
//!   `1e-7`).
//! - `MUST` include the `+` sign for a positive exponent and no leading zeros
//!   in the exponent, matching JavaScript's `Number::toString`.
//!
//! ## Limits
//!
//! - The shortest mantissa digits come from Rust's `{:e}` formatting, which
//!   agrees with JavaScript's shortest round-trip representation for finite
//!   doubles.

/// A number as JavaScript's `String(value)` renders it.
pub(crate) fn Fn(Value: f64) -> Option<String> {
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
		let Formatted = format!("{Value:e}");

		let (Mantissa, Exponent) = Formatted.split_once('e')?;

		let Exponent: i32 = Exponent.parse().ok()?;

		let Sign = match Exponent >= 0 {
			true => "+",

			false => "-",
		};

		return Some(format!("{Mantissa}e{Sign}{}", Exponent.abs()));
	}

	Some(Value.to_string())
}

#[cfg(test)]
mod Tests;
