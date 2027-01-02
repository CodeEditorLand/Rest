//! # Rewrite::Shapes::Payload::Table::Payload_Table: whether the named payload is enabled (not listed in the disabled payload schema rows)
//!
//! ## Contract
//!
//! - `Const`: the payload table, in the order the programs prepend, projected
//!   from the `Schema::PayloadTable_Rows()` owner (every payload row is a
//!   `Common::Notice::Container<PayloadTableKind>`). It is a `LazyLock` because
//!   `PartZIndex` assembles its program from the compiled injector and the
//!   sibling stylesheet asset at first use, and only when that payload is
//!   enabled; a disabled payload carries no program so the first rewrite never
//!   pays for assembling code that cannot be emitted.
//! - Disabled payloads are projected as `Policy::Schema::Rewrite::PayloadDisabled::Kind::Struct`
//!   rows (`Policy::Schema::Rewrite::PayloadDisabled::Containers::Fn`), temporarily switched off without
//!   deleting their definitions from the schema table. `Live::Entries()`
//!   filters these names out, so a disabled payload contributes neither its
//!   program nor its marker to generated workbench output and cannot be
//!   re-introduced through a live payload directory.
//! - `Enabled(Name)`: whether a payload name is not in the schema's disabled
//!   payload rows.
//! - The lazy-paint, interactivity and macOS titlebar offset stylesheets live
//!   as real `.css` assets under `Rewrite/Style/`, emitted by `Apply::Files`
//!   through `Table::Asset_Table`. Their payload programs link the emitted
//!   asset instead of assembling CSS strings at runtime.
//!
//! ## Disabled for now
//!
//! - `PartZIndex` is disabled: the injected z-index ladder broke workbench
//!   layering, leaving HTML `.monaco-action-bar` menus rendering behind the
//!   workbench. To re-enable it, remove the `PartZIndex` row from
//!   `Policy::Schema::Rewrite::PayloadDisabled::Containers::Fn()`; the entry, its compiled
//!   injector (`Entry/Part_Z.rs`), and its stylesheet
//!   (`Program/Payload/PartZIndex.css`) are preserved.

mod Schema;

/// Whether the named payload is enabled (not listed in the disabled payload
/// schema rows).
pub(crate) fn Enabled(Name: &str) -> bool {
	!crate::Policy::Schema::Rewrite::PayloadDisabled::Names::Fn()
		.iter()
		.any(|Each| *Each == Name)
}

/// The payload table, in the order the programs prepend, projected from the
/// `Schema::PayloadTable_Rows()` owner.
pub(crate) static Const: std::sync::LazyLock<[Entry; 15]> =
	std::sync::LazyLock::new(|| {
		let Rows = Schema::PayloadTable_Rows();

		assert_eq!(Rows.len(), 15, "payload table row count");

		Rows.try_into().ok().expect("payload table rows")
	});

use crate::Rewrite::Shapes::Payload::Contract::Entry::ContractEntryRow as Entry;
