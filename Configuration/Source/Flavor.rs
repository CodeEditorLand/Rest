//! # Flavor: which build this run is producing
//!
//! ## What this is
//!
//! The closed set of products Rest can build, the spelling each is declared
//! with, and the two questions a caller asks of one: what is it called, and
//! does it serve the tree itself.
//!
//! ## Why it exists
//!
//! The set existed as text. `Server::Product` returned `&'static str` and two
//! call sites compared it against the literal `"Server"`, so a flavour that
//! also serves would have needed every comparison found and edited, and a typo
//! in one of them would compare unequal forever without failing anything. A
//! closed set carried as a string is a set with no membership rule.
//!
//! ## What it refuses
//!
//! - A default: an unknown spelling is reported and the run ends. Defaulting
//!   would let `Product=Staitc` build a server tree and report success, which
//!   is a wrong tree that looks like a right one.
//! - A fourth flavour: the set is the three this deriver realises. `IPC` is
//!   declared and not yet implemented, which is why it is named here rather
//!   than left to be discovered.
//! - An empty spelling as a flavour: `Product=""` is unset, and unset means the
//!   default product, not a flavour called nothing.

/// The product one run builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	/// The node server, which serves the tree itself.
	Server,

	/// The static tree, served by the shell instead.
	Static,

	/// The IPC transport, declared and not yet implemented.
	IPC,
}

impl Enum {
	/// Read a flavour from its declared spelling.
	pub fn Parse(Value:&str) -> Self {
		match Value {
			"Static" => Enum::Static,

			"IPC" => Enum::IPC,

			"Server" | "" => Enum::Server,

			Other => {
				eprintln!(
					"refused	Product={} (expected Server, Static or IPC)",
					Other
				);

				std::process::exit(1);
			},
		}
	}

	/// The spelling this flavour is declared with.
	pub fn As_str(&self) -> &'static str {
		match self {
			Enum::Server => "Server",

			Enum::Static => "Static",

			Enum::IPC => "IPC",
		}
	}

	/// The compiled modules this flavour starts from, or `None` when it has no
	/// entry set yet.
	///
	/// Every path here is the `.js` a `.ts` of that name compiles to, and all
	/// five sources exist in the pinned dependency: `workbench.web.main.ts`,
	/// `code/browser/workbench/workbench.ts`,
	/// `code/electron-browser/workbench/workbench.ts`,
	/// `server/node/server.main.ts` and `api/node/extensionHostProcess.ts`.
	pub fn Entries(&self) -> Option<&'static [&'static str]> {
		match self {
			// The node server serves the web workbench and runs the extension
			// host; `server.main.js` is its own entry.
			Enum::Server => {
				Some(&[
					"vs/workbench/workbench.web.main.js",
					"vs/code/browser/workbench/workbench.js",
					"vs/server/node/server.main.js",
					"vs/workbench/api/node/extensionHostProcess.js",
				])
			},

			// The shell serves the same workbench and starts no node process,
			// so neither `server.main.js` nor the extension host is an entry
			// here.
			Enum::Static => {
				Some(&[
					"vs/workbench/workbench.web.main.js",
					"vs/code/browser/workbench/workbench.js",
				])
			},

			// Declared and not implemented: an entry set invented now would be
			// a reachability answer about a product that does not exist.
			Enum::IPC => None,
		}
	}

	/// Whether this flavour serves the tree itself.
	pub fn Serves(&self) -> bool {
		match self {
			Enum::Server => true,

			Enum::Static => false,

			Enum::IPC => false,
		}
	}
}
