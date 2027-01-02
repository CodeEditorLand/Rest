//! # Fact::Upstream::Contribution::Projection::Rows: build the typed contribution registry store rows
//!
//! ## Contract
//!
//! - `Fn(&Model::Struct) -> Vec<Store::Derived::Row::DerivedRowType>`: builds
//!   the typed `Derived::ContributionRegistry` rows keyed `<Table>/<Index>` for
//!   every command, menu, keybinding, when-clause, configuration, view,
//!   activation and classified contributes section row.
//! - `MUST` carry the command dispatch contract columns (source, owner,
//!   dispatch, reply, reason) and the projection provenance.
//!
//! ## Limits
//!
//! - Pure row construction; publication stays in `Store::Write`.

/// Build the typed `Derived::ContributionRegistry` rows for the shared store.
///
/// Every command, menu, keybinding, when-clause, configuration, view,
/// activation and classified contributes section row is keyed by its table and
/// index; the command rows carry the typed dispatch contract (source, owner,
/// dispatch, reply, reason).
pub fn Fn(Model: &Model::Struct) -> Vec<Store::Derived::Row::DerivedRowType> {
	let Source_Digest = Model.Digest.as_str();

	let Row =
		|Key: String, Values: Vec<Store::Derived::Column::DerivedColumn>| {
			Store::Derived::Row::DerivedRowType {
				Kind:
					Store::Derived::Kind::DerivedKindEnum::ContributionRegistry,

				Key,

				Values,

				Provenance: Constant::Derived_Provenance::Const.to_string(),

				Source_Digest: Source_Digest.to_string(),
			}
		};

	let mut Out: Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	for (Index, Each) in Model.Commands.iter().enumerate() {
		Out.push(Row(
			format!("Command/{Index:05}"),
			vec![
				Column::Text::Fn("ID", &Each.ID),
				Column::Text::Fn("Side", &Each.Side),
				Column::Text::Fn("Derivation", &Each.Derivation),
				Column::List::Fn("Derivations", &Each.Derivations),
				Column::Text::Fn("Handler_Key", &Each.Handler_Key),
				Column::Text::Fn("Arguments", &Each.Arguments),
				Column::Flag::Fn("Routed", Each.Routed),
				Column::Text::Fn("Owner", &Each.Owner),
				Column::Text::Fn("Capability", &Each.Capability),
				Column::Text::Fn("State", &Each.State),
				Column::Text::Fn("Dispatch", &Each.Dispatch),
				Column::Text::Fn("Reply", &Each.Reply),
				Column::Text::Fn("Source", &Each.Source),
				Column::Text::Fn("Reason", &Each.Reason),
				Column::Text::Fn("Route_Owner", &Each.Route_Owner),
				Column::Text::Fn("Source_Owner", &Each.Source_Owner),
				Column::List::Fn("Modules", &Each.Modules),
				Column::List::Fn("Manifest_Owners", &Each.Manifest_Owners),
				Column::List::Fn("Enablement", &Each.Enablement),
				Column::Indices::Fn("Menus", &Each.Menus),
				Column::Indices::Fn("Keybindings", &Each.Keybindings),
				Column::Indices::Fn("Views", &Each.Views),
				Column::Unsigned::Fn("Menu_Count", Each.Menu_Count),
				Column::Unsigned::Fn("Keybinding_Count", Each.Keybinding_Count),
				Column::Unsigned::Fn("Activation_Count", Each.Activation_Count),
			],
		));
	}

	for (Index, Each) in Model.Menus.iter().enumerate() {
		Out.push(Row(
			format!("Menu/{Index:05}"),
			vec![
				Column::Text::Fn("Menu", &Each.Menu),
				Column::Text::Fn("Command", &Each.Command),
				Column::Text::Fn("Group", &Each.Group),
				Column::Text::Fn("When", &Each.When),
				Column::Text::Fn("Owner", &Each.Owner),
				Column::Text::Fn("Module", &Each.Module),
				Column::Unsigned::Fn("Line", Each.Line as usize),
			],
		));
	}

	for (Index, Each) in Model.Keybindings.iter().enumerate() {
		Out.push(Row(
			format!("Keybinding/{Index:05}"),
			vec![
				Column::Text::Fn("Command", &Each.Command),
				Column::Text::Fn("Key", &Each.Key),
				Column::Text::Fn("When", &Each.When),
				Column::Text::Fn("Platform", &Each.Platform),
				Column::Text::Fn("Owner", &Each.Owner),
				Column::Text::Fn("Module", &Each.Module),
				Column::Unsigned::Fn("Line", Each.Line as usize),
			],
		));
	}

	for (Index, Each) in Model.When_Clauses.iter().enumerate() {
		Out.push(Row(
			format!("WhenClause/{Index:05}"),
			vec![
				Column::Text::Fn("Expression", &Each.Expression),
				Column::Text::Fn("Kind", &Each.Kind),
				Column::Text::Fn("Subject", &Each.Subject),
				Column::Text::Fn("Owner", &Each.Owner),
			],
		));
	}

	for (Index, Each) in Model.Configurations.iter().enumerate() {
		Out.push(Row(
			format!("Configuration/{Index:05}"),
			vec![
				Column::Text::Fn("Key", &Each.Key),
				Column::Text::Fn("Type", &Each.Type),
				Column::Text::Fn("Scope", &Each.Scope),
				Column::Text::Fn("Extension", &Each.Extension),
				Column::Text::Fn("Source", &Each.Source),
				Column::Flag::Fn("Has_Default", Each.Has_Default),
			],
		));
	}

	for (Index, Each) in Model.Views.iter().enumerate() {
		Out.push(Row(
			format!("View/{Index:05}"),
			vec![
				Column::Text::Fn("ID", &Each.ID),
				Column::Text::Fn("Container", &Each.Container),
				Column::Text::Fn("Name", &Each.Name),
				Column::Text::Fn("When", &Each.When),
				Column::Text::Fn("Owner", &Each.Owner),
				Column::Text::Fn("Module", &Each.Module),
				Column::Unsigned::Fn("Line", Each.Line as usize),
			],
		));
	}

	for (Index, Each) in Model.Activations.iter().enumerate() {
		Out.push(Row(
			format!("Activation/{Index:05}"),
			vec![
				Column::Text::Fn("Event", &Each.Event),
				Column::Text::Fn("Owner", &Each.Owner),
			],
		));
	}

	for (Index, Each) in Model.Sections.iter().enumerate() {
		Out.push(Row(
			format!("Section/{Index:05}"),
			vec![
				Column::Text::Fn("Name", &Each.Name),
				Column::Text::Fn("Route", &Each.Route),
				Column::Unsigned::Fn("Extensions", Each.Extensions),
				Column::Unsigned::Fn("Count", Each.Count),
				Column::Unsigned::Fn("Entries", Each.Entries),
			],
		));
	}

	Out
}

use super::{Column, Constant, Model};
