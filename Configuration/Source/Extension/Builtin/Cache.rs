//! # Extension::Builtin::Cache: where verified VSIX archives are kept
//!
//! ## Contract
//!
//! - `File_Name::Fn(&Pin::BuiltinPin) -> String`: `<name>-<version>.vsix`, the
//!   name Mountain's gallery cache and Open VSX both use.
//! - `Directories::Fn() -> Vec<PathBuf>`: the write cache and read-only
//!   fallbacks in lookup order: `LandBuiltinExtensionCache` when set, the
//!   repository `Target/Cache/BuiltinExtension`, `~/.fiddee/cache/extensions`
//!   and `~/.land/cache/extensions`.
//! - `Candidates::Fn(&[PathBuf], &Pin::BuiltinPin) -> Vec<PathBuf>`: one
//!   archive path per directory in order.
//! - `Write::Fn(&Path, &Pin::BuiltinPin, &[u8]) -> Result<(), String>`: writes
//!   the verified bytes atomically through a temporary sibling and reports the
//!   cache error without touching the staged tree.
//!
//! ## Limits
//!
//! - The cache stores archives, not extracted directories; extraction is
//!   repeated into the staging tree from the verified archive on every run.
//! - `Write` replaces an existing archive of the same name; it does not prune
//!   archives for pins the product no longer declares.

/// The archive file name for one pin.
pub mod File_Name;

/// The cache directories in lookup order.
pub mod Directories;

/// Every candidate archive path in lookup order.
pub mod Candidates;

/// Store verified archive bytes in one cache directory.
pub mod Write;
