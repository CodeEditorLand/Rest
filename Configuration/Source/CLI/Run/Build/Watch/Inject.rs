//! # CLI::Run::Build::Watch::Inject: the live-reload client in served HTML
//!
//! ## Contract
//!
//! - `Marker_Begin` / `Marker_End`: the comment pair that delimits the injected
//!   block.
//! - `Fn(Target:&Path, Port:u16) -> usize`: walks `Target` for `.html` files
//!   (skipping `Static`, `node_modules` and `_astro`), replaces an existing
//!   marked block or inserts one before `</body>` (appends when there is no
//!   body), and returns the number of files changed. Idempotent: a file whose
//!   block already names `Port` is left untouched.
//! - `Fn_File(File:&Path, Port:u16) -> bool`: the same patch for one HTML file
//!   (the workbench template the server route renders).
//! - Refuses nothing: an unreadable or unwritable file is skipped.
//!
//! ## Limits
//!
//! - Only `.html` files are patched; JS modules are not touched.
//! - The script is inline; the page's CSP must allow inline scripts (Land's CSP
//!   does).

pub mod Block;

pub mod Collect;

pub mod Contract;

pub mod Fn;

pub mod Fn_File;

pub mod Patch_Text;
