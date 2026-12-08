//! # Identity: snapshot-local handles, separate from durable digests
//!
//! ## What this is
//!
//! Compact integer identities for the things a single compilation talks about -
//! a module, an operation, a resource, a symbol - and one interner that maps a
//! name to its handle deterministically within a snapshot.
//!
//! ## Why it exists
//!
//! The planner, the selector and the dispatcher all compare strings today. That
//! is correct and slow: every comparison allocates nothing but reads a path,
//! and every index is a tree of strings. A handle is four bytes, orders the
//! same way on every run, and cannot be confused with a durable canonical
//! digest because it is a different type.
//!
//! The distinction is the point: a `ModuleId` is meaningful only inside the
//! snapshot that minted it. It is never written to redb, never compared across
//! processes and never used as evidence. Durable identity stays the canonical
//! digest.
//!
//! ## What it refuses
//!
//! - A handle beyond a space's length: `Space::Name` returns `None` rather than
//!   a plausible name.
//! - A non-deterministic mint: handles are assigned in first-seen order from a
//!   `BTreeMap`, so the same sequence of names yields the same handles.
//! - A durable claim: nothing here hashes, and a handle's `u32` is not a
//!   digest.
//!
//! Implementation detail: the four handle types are distinct at compile time,
//! but a `Space` resolves by index and cannot tell which type minted an index.
//! Pass the typed handle through `Snapshot`'s accessors and keep one space per
//! kind; do not hand a raw index from one space to another.

use std::collections::BTreeMap;

/// A module handle, valid only within one snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct ModuleId(pub u32);

/// An operation handle, valid only within one snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct OperationId(u32);

/// A resource handle, valid only within one snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct ResourceId(pub u32);

/// A symbol handle, valid only within one snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct SymbolId(u32);

/// One name space: names in, handles out, names back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Space {
	ByName:BTreeMap<String, u32>,

	ById:Vec<String>,
}

impl Space {
	/// An empty space.
	pub fn New() -> Space { Space::default() }

	/// The handle for a name, minting one on first sight.
	pub fn Id(&mut self, Name:&str) -> u32 {
		match self.ByName.get(Name) {
			Some(Each) => *Each,

			None => {
				let Handle = self.ById.len() as u32;

				self.ByName.insert(Name.to_string(), Handle);

				self.ById.push(Name.to_string());

				Handle
			},
		}
	}

	/// The name behind a handle, or `None` when the handle is not from here.
	pub fn Name(&self, Handle:u32) -> Option<&str> {
		self.ById.get(Handle as usize).map(|Each| Each.as_str())
	}

	/// How many names the space holds.
	pub fn Len(&self) -> usize { self.ById.len() }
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
	pub fn Module(&mut self, Name:&str) -> ModuleId {
		ModuleId(self.Module.Id(Name))
	}

	/// The handle for an operation identity.
	pub fn Operation(&mut self, Name:&str) -> OperationId {
		OperationId(self.Operation.Id(Name))
	}

	/// The handle for a resource identity.
	pub fn Resource(&mut self, Name:&str) -> ResourceId {
		ResourceId(self.Resource.Id(Name))
	}

	/// The handle for a symbol identity.
	pub fn Symbol(&mut self, Name:&str) -> SymbolId {
		SymbolId(self.Symbol.Id(Name))
	}
}
