//! # Replace::Literal: exact literal rewrites with an idempotence marker

/// One literal rewrite.
pub mod Rule;

/// What one replacement pass did.
pub mod Outcome;

/// Apply the rules once, or report the literals that were absent.
pub mod Fn;
