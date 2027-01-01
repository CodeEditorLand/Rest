//! # Extension::Builtin::Verify: SHA-256 verification against a pin
//!
//! ## Contract
//!
//! - `Fn(&[u8], &str) -> Result<(), String>`: checks that `Expected` is a
//!   64-character hexadecimal digest and that the SHA-256 of `Bytes` equals it
//!   (case-insensitive on the expected text, lowercase on the actual digest).
//! - `MUST` use the shared `Hosted::Digest` owners rather than a second hash
//!   implementation (mechanism: `Hosted::Digest::Is_Valid` and
//!   `Hosted::Digest::Bytes`).
//!
//! ## Limits
//!
//! - Whole-buffer verification only; callers read the archive into memory
//!   before verifying, caching and extracting it.

/// Verify `Bytes` against the pin's expected SHA-256.
pub fn Fn(Bytes: &[u8], Expected: &str) -> Result<(), String> {
	if !Hosted::Digest::Is_Valid::Fn(Expected) {
		return Err(format!(
			"expected SHA-256 '{Expected}' is not 64 hexadecimal characters"
		));
	}

	let Actual = Hosted::Digest::Bytes::Fn(Bytes);

	if !Actual.eq_ignore_ascii_case(Expected) {
		return Err(format!(
			"SHA-256 mismatch: expected {Expected}, got {Actual}"
		));
	}

	Ok(())
}
