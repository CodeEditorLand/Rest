//! # Fact::Upstream::PromptLocations::Pointer: the upstream file this collector reads
//!
//! ## Contract
//!
//! - `Const: &str`: the suffix of the one upstream file this collector reads
//!   (`promptSyntax/config/promptFileLocations.ts`); the scan runs this
//!   collector only on that file and passes the full relative path as the
//!   origin file identity (`<Relative>#<Family>.<Name>`).
//! - `MUST` name the real file: the scan matches a path ending with it.
//!
//! ## Limits
//!
//! - A suffix, not a full path: a same-named file elsewhere matches too.

/// The suffix of the upstream file this collector reads.
pub const Const: &str = "promptSyntax/config/promptFileLocations.ts";
