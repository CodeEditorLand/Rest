//! # Test::Patch::Refusal: refusal

#[path = "Refusal/DriftedBytesAreRefused.rs"]
pub mod DriftedBytesAreRefused;

#[path = "Refusal/OverlapIsRefused.rs"]
pub mod OverlapIsRefused;

#[path = "Refusal/ReversedSpanIsRefused.rs"]
pub mod ReversedSpanIsRefused;

#[path = "Refusal/SpanPastTheEndIsRefused.rs"]
pub mod SpanPastTheEndIsRefused;

#[path = "Refusal/SplitCodePointIsRefused.rs"]
pub mod SplitCodePointIsRefused;

#[path = "Refusal/TwoInsertionsAtOnePointAreRefused.rs"]
pub mod TwoInsertionsAtOnePointAreRefused;
