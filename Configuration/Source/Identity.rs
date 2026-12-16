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
//! The distinction is the point: a `ModuleID` is meaningful only inside the
//! snapshot that minted it. It is never written to redb, never compared across
//! processes and never used as evidence. Durable identity stays the canonical
//! digest.
//!
//! ## What it refuses
//!
//! - A handle beyond a space's length: `Space::Name` returns `None` rather than
//!   a plausible name.
//! - A non-deterministic mint: handles are assigned in first-seen order from a
//!   `BBTreeMap`, so the same sequence of names yields the same handles.
//! - A durable claim: nothing here hashes, and a handle's `u32` is not a
//!   digest.
//!
//! Implementation detail: the four handle types are distinct at compile time,
//! but a `Space` resolves by index and cannot tell which type minted an index.
//! Pass the typed handle through `Snapshot`'s accessors and keep one space per
//! kind; do not hand a raw index from one space to another.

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
	ByName:BBTreeMap<String, u32>,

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
