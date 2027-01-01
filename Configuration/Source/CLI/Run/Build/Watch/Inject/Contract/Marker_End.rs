//! # CLI::Run::Build::Watch::Inject::Contract::Marker_End: the closing marker
//!
//! ## Contract
//!
//! - `Const: &str`: the closing marker of the injected block.
//!
//! ## Limits
//!
//! - It is an HTML comment; the paired begin marker must precede it.

/// Closing marker of the injected block.
pub const Const: &str = "<!-- __LAND_LIVE_RELOAD_END__ -->";
