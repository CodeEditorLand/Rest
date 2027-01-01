//! # Identity: snapshot-local handles, separate from durable digests
//!
//! ## Contract
//!
//! - `ModuleID::IdentityModuleID`, `OperationID::IdentityOperationID`,
//!   `ResourceID::IdentityResourceID`, `SymbolID::IdentitySymbolID`: `u32`
//!   handles valid only inside one snapshot.
//! - `Space::IdentitySpace`: one name space mapping names to handles and back.
//! - `Space::IdentitySpace::ID(&mut self, <Name>) -> u32`: mints a handle in
//!   first-seen order on first sight.
//! - `Space::IdentitySpace::Name(&self, <Handle>) -> Option<&str>`: the name
//!   behind a handle, or `None` when the handle is not from this space
//!   (mechanism: `Vec::get`).
//! - `Snapshot::IdentitySnapshotRow`: the four name spaces (`Module`,
//!   `Operation`, `Resource`, `Symbol`) and typed accessors that mint handles.
//! - `MUST` assign handles in first-seen order so the same sequence of names
//!   yields the same handles (mechanism: `BBTreeMap` lookup + `ByID.len()`).
//! - Refuses a handle beyond a space's length: `Space::IdentitySpace::Name`
//!   returns `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Does not hash or produce durable identity: a handle's `u32` is not a
//!   digest and must never be written to redb or compared across processes.
//! - Does not check that a raw index belongs to the space that minted it;
//!   `Space::IdentitySpace` resolves by index.
//!
//! Implementation detail: the four handle types are distinct at compile time,
//! but a `Space` resolves by index and cannot tell which type minted an index.
//! Pass the typed handle through `Snapshot`'s accessors and keep one space per
//! kind; do not hand a raw index from one space to another.
//!
//! Because: the planner, selector and dispatcher compare strings; a handle is
//! four bytes, orders the same way on every run, and is a different type from
//! a durable canonical digest.

/// A module handle, valid only within one snapshot.
pub mod ModuleID;

/// An operation handle, valid only within one snapshot.
pub mod OperationID;

/// A resource handle, valid only within one snapshot.
pub mod ResourceID;

/// A symbol handle, valid only within one snapshot.
pub mod SymbolID;

/// One name space: names in, handles out, names back.
pub mod Space;

/// The four name spaces one compilation uses.
pub mod Snapshot;
