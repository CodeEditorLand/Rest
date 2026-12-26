//! # Fact::Surface::ChannelCall::Channel_Shaped: whether an identifier is channel-shaped
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> bool`: true for `channel`, `Channel`, or a name ending in
//!   `Channel` or `channel`.
//!
//! ## Limits
//!
//! - A name test only; the receiver must still be a direct identifier.

/// Whether an identifier name is channel-shaped.
pub(super) fn Fn(Name:&str) -> bool {

	Name == "channel"
		|| Name == "Channel"
		|| Name.ends_with("Channel")

		|| Name.ends_with("channel")
}
