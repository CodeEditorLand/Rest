//! # Replace: exact literal rewrites with an idempotence marker
//!
//! ## Contract
//!
//! - `Literal::Fn::Fn(Text: &str, Rules: &[Literal::Rule::LiteralRuleRow],
//!   Marker: Option<&str>) -> Literal::Outcome::LiteralOutcomeEnum`: applies
//!   each rule at most once, replaces the first occurrence of its `Find`, and
//!   prepends `<Marker>` when the text changed.
//! - `MUST` return `Unchanged` when a supplied marker is already present
//!   (mechanism: `Text.contains` + early `return`).
//! - Refuses an absent literal: reported in
//!   `Literal::Outcome::LiteralOutcomeEnum::Absent` or
//!   `Literal::Outcome::LiteralOutcomeEnum::Changed { Absent, .. }`, never
//!   counted as applied (mechanism: `contains`/`match`).
//! - Refuses a second application: the marker is the evidence and the text is
//!   returned unchanged.
//!
//! ## Limits
//!
//! - Owns literal text only; a rewrite that must recognise a structure belongs
//!   in `Patch`, computed from an AST node.
//! - Replaces the first occurrence of each literal, not every occurrence.
//! - The marker check is a plain substring test, not a parsed comment.
//!
//! Implementation detail: the first occurrence of each literal is replaced; a
//! rule that must apply everywhere is a different operation and is not spelled
//! here.

/// Exact literal rewrites with an idempotence marker.
pub mod Literal;

/// The package-root layouts this product differs between.
pub mod Package;
