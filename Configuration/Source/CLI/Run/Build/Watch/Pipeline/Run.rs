//! # CLI::Run::Build::Watch::Pipeline::Run: one action per changed owner
//!
//! ## Contract
//!
//! - `Apply`: runs the action for one changed owner.
//! - `VSCode`: compiles one pinned Editor module and realises it.
//! - `Rewrite`: rebuilds the live payload for one Rest rewrite source.
//! - `Refresh_Drag`: re-extracts the drag/no-drag selectors from the tree.
//! - `Cargo`: rebuilds one Rust package with bounded Cargo jobs and records one
//!   `Rest.Cargo` stage.
//! - `Package`: re-runs turbo's `prepublishOnly` for Sky and the changed
//!   package.
//! - `Rust`: rebuilds Mountain's Rust binary.
//! - `Rest`: rebuilds the Rest compiler binary.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Apply;

pub mod Cargo;

pub mod Package;

pub mod Refresh_Drag;

pub mod Rest;

pub mod Rewrite;

pub mod Rust;

pub mod VSCode;
