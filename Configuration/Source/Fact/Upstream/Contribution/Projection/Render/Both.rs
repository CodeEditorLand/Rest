//! # Fact::Upstream::Contribution::Projection::Render::Both: render the Rust and TypeScript registries concurrently
//!
//! ## Contract
//!
//! - `Fn(&Model::Struct) -> (String, String)`: renders the Rust and TypeScript
//!   registries concurrently on the shared rayon pool; byte-identical to the
//!   sequential renders.
//!
//! ## Limits
//!
//! - Pure renders of one model; writing files stays in `Store::Write`.

/// Render the Rust and TypeScript registries concurrently from one model.
pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(Model: &Model::Struct) -> (String, String) {
	rayon::join(|| Rust::Fn(Model), || TypeScript::Fn(Model))
}

use super::{Rust, TypeScript};

use super::super::Model;
