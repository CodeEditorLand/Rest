//! # Fact::Member::Events: the `onDid*` members of the upstream source
//!
//! ## Contract
//!
//! - `From(<Text>, &Program) -> Vec<Store::Lifecycle::Event::Type>`: every
//!   `onDid*` or `onWill*` property or method declared directly on a named
//!   interface or class body (not a nested object type literal inside a
//!   parameter, return type or property annotation), with the owning `Service`,
//!   `Name`, `Signature` slice and `Line`.
//! - `MUST` record the member's line from its name position and its signature
//!   from the member's full span (mechanism: `Key_Name`/`Slice`).
//! - Refuses a member whose name starts with neither `onDid` nor `onWill`, and
//!   a member outside a named interface or class, by emitting no row
//!   (mechanism: `Push` guard).
//!
//! ## Limits
//!
//! - `Module` is left empty; only `Line`, `Name`, `Service` and `Signature` are
//!   filled.
//! - Parse failures are the caller's (`Fact::Scan`) responsibility.
//!
//! Because: `onDid*` events are the state-change surface a machine transition
//! listens to, so deriving them from source lets the `Event` table be compared
//! against it.

pub mod Collector;

pub mod From;
