//! # Fact::Surface::ChannelCall: `channel.call(method, arg)` sites as surfaces
//!
//! ## Contract
//!
//! - `From(<Text>, &Program, <Relative>, &BBTreeMap) ->
//!   Vec<Store::Inventory::Surface::Type>`: every `X.call(<Key>, ...)` where
//!   `X` is a channel-shaped identifier (`channel`, `Channel`, or ending in
//!   `Channel`/`channel`), as surface rows: plane `RendererMain`, mechanism
//!   `channel-call`, key `<Key>`, source `<Relative>:<Line>`, signature the
//!   receiver text…
//! - `MUST` resolve `<Key>` through the literal, file-local constant or enum
//!   table forms (`Match::Extract::Key::Fn` with value form `Const`)...
//! - Refuses a call whose receiver is not channel-shaped or whose property is
//!   not `call`, and a call whose first argument is not a constant key
//!   (mechanism: `match`/`Option`).
//!
//! ## Limits
//!
//! - Only a direct identifier receiver is recognised; a member or parenthesised
//!   receiver produces no row.
//! - The row's method and owner are left empty, and the provider is `Unknown`.
//!
//! Because: `IChannel.call(command, arg)` is the method-level surface, so every
//! method call becomes an inventory entry that joins to its handler and
//! provider.

pub mod Channel_Shaped;

pub mod Collector;

pub mod From;
