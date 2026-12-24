//! # CLI::Run::Build::Watch::Root: the Land workspace and the packages turbo builds
//!
//! ## Contract
//!
//! - `Land() -> anyhow::Result<PathBuf>`: walks up from the current directory
//!   to the directory holding `pnpm-workspace.yaml` and `Element`; refuses when
//!   none is found.
//! - `Package { Name, Dir, Inputs }`: one workspace package that declares a
//!   `prepublishOnly` script, carrying the `prepublishOnly` input globs read
//!   from `turbo.json`.
//! - `Packages(Land) -> Vec<Package>`: reads every `Element/*/package.json` and
//!   keeps the ones with a `prepublishOnly` script, sorted by name; attaches
//!   the `tasks.prepublishOnly.inputs` list from `turbo.json`.
//! - `Watched(Package, Path) -> bool`: whether a changed path matches the
//!   package's `prepublishOnly` input globs (`!` negations win; matching uses
//!   `Exclude::Pattern::Matches`).
//!
//! ## Limits
//!
//! - Reads `package.json` as JSON; a malformed manifest is skipped, not fatal.
//! - Reads `turbo.json` once per `Packages` call; a missing or malformed file
//!   yields no inputs (nothing watched).

pub mod Land;

pub mod Package;

pub mod Packages;

pub mod Watched;
