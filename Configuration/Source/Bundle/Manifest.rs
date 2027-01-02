//! # Bundle::Manifest: the request and manifest of the Rest-Sky bundle protocol
//!
//! ## Contract
//!
//! - `Request`: the `land.rest.bundle.request.v1` document - build id, profile,
//!   route, variant, mode, logical entry, base URL, shims, overlays and the
//!   optional bundler inputs.
//! - `Manifest`: the `land.rest.bundle.v1` document - build identity, the
//!   variant and entry, the declared files with their byte length and SHA-256,
//!   the runtime roots, the input digests and the additive `assets` rows for
//!   runtime assets copied from the compiled tree.
//! - `Hash_Bytes` and `Hash_File`: lowercase SHA-256 hex of bytes or a file.
//! - `Read`, `Write` and `Verify`: parse a manifest, serialise one, and check
//!   every declared file against its bytes and hash.
//! - `Schema`: the one typed manifest schema/vocabulary owner and its
//!   TypeScript projection (`Project::Fn`) consumed by Sky; no duplicate Sky
//!   reader or validator.
//! - Refuses an unknown schema or a missing or mismatched file as `Err`.
//!
//! ## Limits
//!
//! - The manifest is a directory contract: it does not embed the bundle's
//!   contents, and `Verify` checks only the files listed in it (every asset
//!   must also be listed consistently in `files`).
//! - It does not validate request policy; `Bundle::Workbench` owns the variant,
//!   mode, entry and base checks.

pub mod Constants;

pub mod Hash;

pub mod Model;

pub mod Read;

pub mod Schema;

pub mod Verify;

pub mod Write;

#[cfg(test)]
mod Tests;
