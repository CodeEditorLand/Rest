//! # CLI::Run::Build::Watch::Inject::Contract::Marker_Begin: the opening marker
//!
//! ## Contract
//!
//! - `Const: &str`: the opening marker of the injected block.
//!
//! ## Limits
//!
//! - It is an HTML comment; the paired end marker must follow it.

/// Opening marker of the injected block.
pub const Const: &str = "<!-- __LAND_LIVE_RELOAD_BEGIN__ -->";
