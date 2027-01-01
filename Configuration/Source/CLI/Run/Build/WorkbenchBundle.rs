//! # CLI::Run::Build::WorkbenchBundle: the `WorkbenchBundle` verb
//!
//! ## Contract
//!
//! - `BuildWorkbenchBundle`: the parsed arguments of one bundle request - the
//!   request JSON path and the output directory.
//! - `Fn(&Struct) -> anyhow::Result<()>`: reads the request from `--Request`
//!   (or `LAND_REST_BUNDLE_REQUEST`), resolves the output directory from
//!   `--Out` (or the request's `outDir`), runs `Bundle::Workbench::Fn`, and
//!   prints the manifest path and file count.
//! - Refuses a missing request path, an unreadable or unparsable request, and a
//!   missing output directory as `Err`.
//!
//! ## Limits
//!
//! - It does not compile the tree: the compiled tree must already exist under
//!   one of the paths `Bundle::Workbench` searches.

pub mod Fn;

/// The arguments of one `WorkbenchBundle` run.
pub struct BuildWorkbenchBundle {
	/// Path to the request JSON, or `None` to read the environment variable.
	pub Request: Option<String>,

	/// Bundle output directory, or `None` to use the request's `outDir`.
	pub Out: Option<String>,
}
