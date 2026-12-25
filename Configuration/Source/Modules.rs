//! # Modules: place the node packages a derived set names
//!
//! ## Contract
//!
//! - `Resolves::Fn(<Name>) -> bool`: whether `<Name>/package.json` exists in a
//!   `node_modules` directory on the path from the working directory to the
//!   filesystem root.
//! - `Place::Fn(<Names>, <Destination>, <Aliases>) -> anyhow::Result<()>`:
//!   resolves the dependency closure of `<Names>` from the workspace
//!   `node_modules`, copies each package into `<Destination>/<name>` (or its
//!   alias) and prints the placed, missing and failed counts.
//! - `MUST` follow each package's `dependencies` keys into the closure,
//!   resolving each child from the requiring package's real directory first
//!   (nested `node_modules`, and the virtual-store sibling a pnpm link points
//!   beside) and falling back to the workspace `node_modules` roots
//!   (mechanism: queue of `(package, requiring directory, optional)` and
//!   `ResolveFrom::Fn`).
//! - `MUST` follow `optionalDependencies` too when they resolve and their
//!   `os`/`cpu`/`libc` constraints accept the host; an absent or
//!   platform-incompatible optional dependency is skipped silently, never
//!   reported missing (mechanism: `HostCompatible` and the optional queue
//!   flag). This places the host's native watcher, CA-cert and proxy helper
//!   packages that pnpm keeps out of the top-level `node_modules`.
//! - `MUST` skip what a placed package never needs at runtime: source maps
//!   (`*.map`), type declarations (`*.d.ts`), nested `node_modules` (the
//!   closure places every dependency flat), native build intermediates (`obj/`,
//!   `obj.target/`), and platform prebuild directories for every platform other
//!   than the build host (mechanism: `Exclusions::Fn`).
//! - `MUST` honour an alias `(package, placed name)` for the destination name
//!   (mechanism: `Aliases` lookup).
//! - Refuses a package that resolves to no installed directory as a silent
//!   drop: it is recorded in `Missing` and reported by name (mechanism:
//!   `Let_Some` fallback + warning loop).
//! - Refuses a failed copy as silent: the package is counted in `Failed` and
//!   warned (mechanism: `match` on `Artifact::Model::Outcome::Enum`).
//!
//! ## Limits
//!
//! - Does not fail the call on a missing package: it records and reports it,
//!   then returns `Ok(())`.
//! - Does not read a lockfile or resolve versions; it copies whatever directory
//!   Node-style resolution finds first from the requiring package, then the
//!   workspace `node_modules` roots.
//! - Does not evaluate `engines`, `libc` variants beyond the target environment
//!   tag, or peer dependencies; optional packages for other platforms are
//!   skipped rather than placed.
//! - Does not verify a copied package's integrity.
//!
//! Because: two placements need the same closure walk; one implementation
//! means one resolution rule, one missing-package report and one copy path.

/// One resolved package: its name and the directory it was found in.
pub mod Package;

/// The `node_modules` directories on the path from the working directory to
/// the filesystem root that exist.
pub mod Roots;

/// Resolve a dependency from the requiring package's real directory.
pub mod ResolveFrom;

/// Whether a package resolves from the workspace `node_modules`.
pub mod Resolves;

/// The host platform directory name (`darwin-arm64`, `linux-x64`, ...).
pub mod Host_Platform;

/// Path patterns a placed package never needs at runtime, with the reason.
pub mod Prune;

/// Platform directory names a prebuilt package can ship (`prebuilds/<name>`,
/// `bin/<name>`).
pub mod Platforms;

/// What a placed package never needs at runtime: the declared `Prune`
/// patterns plus the prebuild directories of every platform but the host's.
pub mod Exclusions;

/// Place every package in the closure of `Names` into `Destination`.
pub mod Place;
