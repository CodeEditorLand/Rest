//! # Fact::Upstream::Contribution::Projection::Canonical: the canonical text hashed into the model digest
//!
//! ## Contract
//!
//! - `Fn(&Model::Struct) -> String`: deterministic, language-neutral text of
//!   the schema, command, menu, keybinding, when-clause, configuration, view,
//!   activation and section rows, with every text field escaped through
//!   `Hosted::Escape::Record::Fn`.
//!
//! ## Limits
//!
//! - Findings are not part of the canonical text; row order is the model
//!   order.

/// Canonical text hashed into `Model.Digest`; deterministic and
/// language-neutral.
pub fn Fn(Model: &Model::Struct) -> String {
	let mut Out = String::new();

	let _ = writeln!(Out, "schema\t{}", Model.Schema);

	for Row in &Model.Commands {
		let _ = writeln!(
			Out,
			"command\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}",
			Hosted::Escape::Record::Fn(&Row.ID),
			Hosted::Escape::Record::Fn(&Row.Side),
			Hosted::Escape::Record::Fn(&Row.Derivation),
			Hosted::Escape::Record::Fn(&Row.Derivations.join(",")),
			Hosted::Escape::Record::Fn(&Row.Handler_Key),
			Hosted::Escape::Record::Fn(&Row.Arguments),
			Row.Routed,
			Hosted::Escape::Record::Fn(&Row.Owner),
			Hosted::Escape::Record::Fn(&Row.Capability),
			Hosted::Escape::Record::Fn(&Row.State),
			Hosted::Escape::Record::Fn(&Row.Dispatch),
			Hosted::Escape::Record::Fn(&Row.Reply),
			Hosted::Escape::Record::Fn(&Row.Source),
			Hosted::Escape::Record::Fn(&Row.Reason),
			Hosted::Escape::Record::Fn(&Row.Route_Owner),
			Hosted::Escape::Record::Fn(&Row.Source_Owner),
			Hosted::Escape::Record::Fn(&Row.Modules.join(",")),
			Hosted::Escape::Record::Fn(&Row.Manifest_Owners.join(",")),
			Hosted::Escape::Record::Fn(&Row.Enablement.join(",")),
			Fold::Join_Indices::Fn(&Row.Menus),
			Fold::Join_Indices::Fn(&Row.Keybindings),
			Fold::Join_Indices::Fn(&Row.Views),
			Row.Menu_Count,
			Row.Keybinding_Count,
			Row.Activation_Count
		);
	}

	for Row in &Model.Menus {
		let _ = writeln!(
			Out,
			"menu\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
			Hosted::Escape::Record::Fn(&Row.Menu),
			Hosted::Escape::Record::Fn(&Row.Command),
			Hosted::Escape::Record::Fn(&Row.Group),
			Hosted::Escape::Record::Fn(&Row.When),
			Hosted::Escape::Record::Fn(&Row.Owner),
			Hosted::Escape::Record::Fn(&Row.Module),
			Row.Line
		);
	}

	for Row in &Model.Keybindings {
		let _ = writeln!(
			Out,
			"keybinding\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
			Hosted::Escape::Record::Fn(&Row.Command),
			Hosted::Escape::Record::Fn(&Row.Key),
			Hosted::Escape::Record::Fn(&Row.When),
			Hosted::Escape::Record::Fn(&Row.Platform),
			Hosted::Escape::Record::Fn(&Row.Owner),
			Hosted::Escape::Record::Fn(&Row.Module),
			Row.Line
		);
	}

	for Row in &Model.When_Clauses {
		let _ = writeln!(
			Out,
			"when\t{}\t{}\t{}\t{}",
			Hosted::Escape::Record::Fn(&Row.Expression),
			Hosted::Escape::Record::Fn(&Row.Kind),
			Hosted::Escape::Record::Fn(&Row.Subject),
			Hosted::Escape::Record::Fn(&Row.Owner)
		);
	}

	for Row in &Model.Configurations {
		let _ = writeln!(
			Out,
			"configuration\t{}\t{}\t{}\t{}\t{}\t{}",
			Hosted::Escape::Record::Fn(&Row.Key),
			Hosted::Escape::Record::Fn(&Row.Type),
			Hosted::Escape::Record::Fn(&Row.Scope),
			Hosted::Escape::Record::Fn(&Row.Extension),
			Hosted::Escape::Record::Fn(&Row.Source),
			Row.Has_Default
		);
	}

	for Row in &Model.Views {
		let _ = writeln!(
			Out,
			"view\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
			Hosted::Escape::Record::Fn(&Row.ID),
			Hosted::Escape::Record::Fn(&Row.Container),
			Hosted::Escape::Record::Fn(&Row.Name),
			Hosted::Escape::Record::Fn(&Row.When),
			Hosted::Escape::Record::Fn(&Row.Owner),
			Hosted::Escape::Record::Fn(&Row.Module),
			Row.Line
		);
	}

	for Row in &Model.Activations {
		let _ = writeln!(
			Out,
			"activation\t{}\t{}",
			Hosted::Escape::Record::Fn(&Row.Event),
			Hosted::Escape::Record::Fn(&Row.Owner)
		);
	}

	for Row in &Model.Sections {
		let _ = writeln!(
			Out,
			"section\t{}\t{}\t{}\t{}\t{}",
			Hosted::Escape::Record::Fn(&Row.Name),
			Hosted::Escape::Record::Fn(&Row.Route),
			Row.Extensions,
			Row.Count,
			Row.Entries
		);
	}

	Out
}

use std::fmt::Write as _;

use super::{Fold, Model};
