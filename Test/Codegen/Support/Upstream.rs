//! # Test::Codegen::Support::Upstream: the vendored upstream repository this crate compiles

/// The vendored upstream repository this crate compiles.
pub fn Fn() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src")
}

use std::path::PathBuf;

use oxc_allocator::Allocator;
use oxc_codegen::Codegen;
use oxc_span::SourceType;
