//! # Facts::Scan::Partial: what one file contributed to the pass
//!
//! ## What this is
//!
//! The per-file result of the scan: every record each collector produced from
//! one parsed file, the service references it made, the mined motif hits, the
//! matcher counts, and whether the file was scanned or skipped.
//!
//! ## Why it exists
//!
//! The scan is parallel per file and merged in walk order; one value per file
//! is what lets the merge stay a plain fold and keeps the record lists in the
//! order a sequential pass produced.
//!
//! ## What it refuses
//!
//! - A second coverage counter: `Scanned` and `Skipped` are one flag per file
//!   (1 or 0), summed by the merge.
//! - A lost module name: `Module` is the root-relative path, set before any
//!   collector runs so an early skip still names its file.

/// What one file contributed to the pass.
#[derive(Default)]
pub struct Struct {
	pub Services:Vec<Store::Service::Type>,

	pub Channels:Vec<Store::Channel::Type>,

	pub Schemas:Vec<Store::Schema::Type>,

	pub Proxies:Vec<Store::Proxy::Type>,

	pub Conditions:Vec<Store::Condition::Type>,

	pub Commands:Vec<Store::Command::Type>,

	pub Keybindings:Vec<Store::Keybinding::Type>,

	pub ExtensionPoints:Vec<Store::ExtensionPoint::Type>,

	pub Menus:Vec<Store::Menu::Type>,

	pub StateFamilies:Vec<Store::StateFamily::Type>,

	pub Events:Vec<Store::Event::Type>,

	pub Surfaces:Vec<Store::Surface::Type>,

	pub Mined:Vec<crate::Facts::Mine::Hit>,

	pub Matched:bbtree::unsync::BBTreeMap<String, usize>,

	pub Module:String,

	pub References:Vec<(String, String)>,

	pub Scanned:usize,

	pub Skipped:usize,
}
