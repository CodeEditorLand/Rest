//! # Fact::Upstream::EffectClaims::Wires: the wire strings of the channel table
//!
//! ## Contract
//!
//! - `Fn(<Channel>) -> Result<BBTreeSet<String>, String>`: collects the wire
//!   strings of every `Common::IPC::Descriptor::Table::Channels()` row; the
//!   `Channel` path is retained only for the signature/error context because
//!   the canonical descriptor table is the one wire owner.
//! - Refuses an empty descriptor channel set as `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads the canonical Descriptor table only; duplicate wires collapse in the
//!   returned set.

/// The wire strings declared by the canonical `Common::IPC::Descriptor::Table::Channels()` rows.
pub fn Fn(Channel: &Path) -> Result<BBTreeSet<String>, String> {
	let Wires: BBTreeSet<String> = Common::IPC::Descriptor::Table::Channels()
		.iter()
		.map(|Each| Each.Wire.to_string())
		.collect();

	if Wires.is_empty() {
		return Err(format!(
			"effect claims {}: Common::IPC::Descriptor::Table::Channels() returned no wires",
			Channel.display()
		));
	}

	Ok(Wires)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
