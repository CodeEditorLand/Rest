//! # Compiler::Watch::Rebuild: what a rebuild must do
//!
//! ## What this is
//!
//! The seam the watch loop is generic over: one method that rebuilds one
//! changed file and says what happened.
//!
//! ## Why it exists
//!
//! The loop's only external dependency is the build itself. Naming it as a
//! trait lets a probe hand the loop a scripted outcome - a compile error, a
//! build that cannot run - so the loop's handling of each is measured without a
//! compiler, a source tree or a real watcher.
//!
//! ## What it refuses
//!
//! - A blocking build: the method returns a `Send` future, so the loop awaits
//!   it rather than blocking the runtime.

use crate::{Compiler::Run::Failure::Enum as Failure, Configuration};

/// One rebuild of one changed file.
///
/// ## Why it exists
///
/// The loop's only external dependency is the build itself. Naming it as a
/// trait lets a probe hand the loop a scripted outcome - a compile error, a
/// build that cannot run - so the loop's handling of each is measured without
/// a compiler, a source tree or a real watcher.
pub trait Trait: Sync {
	/// Rebuild one changed file and say what happened.
	fn Fn(
		&self,

		Options:Configuration::Compile::Struct,
	) -> impl std::future::Future<Output = Result<(), Failure>> + Send;
}
