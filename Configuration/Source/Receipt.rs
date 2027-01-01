//! # Receipt: what was realised, not that a comment exists
//!
//! ## Contract
//!
//! - `Fn::Fn(Subject: &str, Payload: &str, Output: &str) ->
//!   Option<Receipt::ReceiptReceiptRow>`: builds a receipt with the subject and the
//!   fingerprints of the payload and output.
//! - `Satisfied::Fn(Receipt: &Receipt::ReceiptReceiptRow, Text: &str) -> bool`: whether
//!   `<Text>`'s fingerprint equals the receipt's `Output`.
//! - `SatisfiedFor::Fn(Receipt: &Receipt::ReceiptReceiptRow, Payload: &str, Text: &str) ->
//!   bool`: whether `<Text>` matches the receipt's `Output` and `<Payload>`
//!   matches its `Payload` fingerprint.
//! - `Fingerprint::Fn(Value: &str) -> String`: the stable 64-bit FNV-1a
//!   fingerprint of `<Value>` as 16 lowercase hex digits.
//! - Refuses an empty or whitespace-only subject, or an empty payload: `Fn::Fn`
//!   returns `None` (mechanism: `match` on `trim().is_empty()`/`is_empty`).
//! - Refuses a text whose digest differs: `Satisfied::Fn` is false, so a stale
//!   module is re-realised rather than trusted.
//!
//! ## Limits
//!
//! - The fingerprint is FNV-1a, a value identity for comparison, not a
//!   cryptographic digest or a security boundary.
//! - `Payload` is checked for emptiness without trimming; `Subject` is trimmed.
//!
//! Implementation detail: the digest is the same FNV-1a the marker uses, so a
//! marker and a receipt can never disagree about a payload's identity.

/// One realisation, as evidence.
pub mod Receipt;

/// Build a receipt for one realisation.
pub mod Fn;

/// Whether this text is the realisation the receipt describes.
pub mod Satisfied;

/// Whether this text is the realisation for this payload.
pub mod SatisfiedFor;

/// A stable fingerprint of one value.
pub mod Fingerprint;
