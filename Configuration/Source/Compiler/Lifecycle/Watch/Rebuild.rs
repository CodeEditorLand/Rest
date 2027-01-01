//! # Compiler::Lifecycle::Watch::Rebuild: what a rebuild must do
//!
//! ## Contract
//!
//! - `Trait: Sync`: the seam the watch loop is generic over.
//! - `Fn(&self, Options) -> impl Future<Output = Result<(),
//!   Failure::RunFailure>> + Send`: rebuilds one changed file and says what
//!   happened.
//! - `MUST NOT` block the runtime: the method returns a `Send` future the loop
//!   awaits (mechanism: return type).
//!
//! ## Limits
//!
//! - The trait fixes no timeout, cancellation or concurrency limit on a
//!   rebuild.
//!
//! Because: naming the build as a trait lets a probe hand the loop a scripted
//! outcome - a compile error, a build that cannot run - without a compiler, a
//! source tree or a real watcher.

/// One rebuild of one changed file.
///
/// Implementations return a `Send` future so the watch loop can await a
/// rebuild without blocking the runtime.
pub trait WatchRebuild: Sync {
	/// Rebuild one changed file and say what happened.
	///
	/// Returns `Ok(())` on a successful rebuild and a `Failure::RunFailure` for
	/// a compile diagnostic or a pipeline that cannot run.
	fn Fn(
		&self,

		Options: Configuration::Request::Compile::RequestCompileRow,
	) -> impl std::future::Future<Output = Result<(), Failure::RunFailure>> + Send;
}

use crate::{Compiler::Lifecycle::Run::Failure, Configuration};
