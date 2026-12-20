//! # Identity: snapshot-local handles, separate from durable digests
//!
//! ## Contract
//!
//! - `ModuleID`, `OperationID`, `ResourceID`, `SymbolID`: `u32` handles valid
//!   only inside one snapshot.
//! - `Space`: one name space mapping names to handles and back.
//! - `Space::ID(&mut self, <Name>) -> u32`: mints a handle in first-seen order
//!   on first sight.
//! - `Space::Name(&self, <Handle>) -> Option<&str>`: the name behind a handle,
//!   or `None` when the handle is not from this space (mechanism: `Vec::get`).
//! - `Snapshot`: the four name spaces (`Module`, `Operation`, `Resource`,
//!   `Symbol`) and typed accessors that mint handles.
//! - `MUST` assign handles in first-seen order so the same sequence of names
//!   yields the same handles (mechanism: `BBTreeMap` lookup + `ByID.len()`).
//! - Refuses a handle beyond a space's length: `Space::Name` returns `None`
//!   (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Does not hash or produce durable identity: a handle's `u32` is not a
//!   digest and must never be written to redb or compared across processes.
//! - Does not check that a raw index belongs to the space that minted it;
//!   `Space` resolves by index.
//!
//! Implementation detail: the four handle types are distinct at compile time,
//! but a `Space` resolves by index and cannot tell which type minted an index.
//! Pass the typed handle through `Snapshot`'s accessors and keep one space per
//! kind; do not hand a raw index from one space to another.
//!
//! Because: the planner, selector and dispatcher compare strings; a handle is
//! four bytes, orders the same way on every run, and is a different type from
//! a durable canonical digest.

use bbtree::unsync::BBTreeMap;

/// A module handle, valid only within one snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct ModuleID(pub u32);

/// An operation handle, valid only within one snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct OperationID(u32);

/// A resource handle, valid only within one snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct ResourceID(pub u32);

/// A symbol handle, valid only within one snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct SymbolID(u32);

/// One name space: names in, handles out, names back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Space {

	/// Names mapped to their handles.
	ByName:BBTreeMap<String, u32>,

	/// Handles in first-seen order, indexed by handle.
	ByID:Vec<String>,
}

impl Space {

	/// An empty space.
	pub fn New() -> Space { Space::default() }

	/// The handle for a name, minting one on first sight.
	pub fn ID(&mut self, Name:&str) -> u32 {
		match self.ByName.get(Name) {
			Some(Each) => *Each,

			None => {
				let Handle = self.ByID.len() as u32;

				self.ByName.insert(Name.to_string(), Handle);

				self.ByID.push(Name.to_string());

				Handle
			},
		}
	}

	/// The name behind a handle, or `None` when the handle is not from here.
	pub fn Name(&self, Handle:u32) -> Option<&str> {
		self.ByID.get(Handle as usize).map(|Each| Each.as_str())
	}

	/// How many names the space holds.
	pub fn Len(&self) -> usize { self.ByID.len() }
}

/// The four name spaces one compilation uses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {

	/// Module identities.
	pub Module:Space,

	/// Operation identities.
	pub Operation:Space,

	/// Resource identities.
	pub Resource:Space,

	/// Symbol identities.
	pub Symbol:Space,
}

impl Snapshot {

	/// An empty snapshot.
	pub fn New() -> Snapshot { Snapshot::default() }

	/// The handle for a module identity.
	pub fn Module(&mut self, Name:&str) -> ModuleID {
		ModuleID(self.Module.ID(Name))
	}

	/// The handle for an operation identity.
	pub fn Operation(&mut self, Name:&str) -> OperationID {
		OperationID(self.Operation.ID(Name))
	}

	/// The handle for a resource identity.
	pub fn Resource(&mut self, Name:&str) -> ResourceID {
		ResourceID(self.Resource.ID(Name))
	}

	/// The handle for a symbol identity.
	pub fn Symbol(&mut self, Name:&str) -> SymbolID {
		SymbolID(self.Symbol.ID(Name))
	}
}
