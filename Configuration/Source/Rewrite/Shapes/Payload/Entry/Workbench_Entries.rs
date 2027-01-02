//! # Rewrite::Shapes::Payload::Entry::Workbench_Entries: every workbench entry module, derived from the shared `Common::Bundle::Workbench::Entries` owner: the browser, Electron desktop and Sessions desktop entries

/// Every workbench entry module, derived from the shared
/// `Common::Bundle::Workbench::Entries` owner: the browser entry (Server route,
/// Sky static routes), the Electron desktop entry and the Sessions desktop
/// entry. The `sessions` bundle variant boots `sessions.js` directly, so it
/// must receive the same shell payloads as the other two entries.
pub(crate) const Const: &[&str] = &[
	Common::Bundle::Workbench::Entries::Browser::Const,
	Common::Bundle::Workbench::Entries::Electron::Const,
	Common::Bundle::Workbench::Entries::Sessions::Const,
];

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
