//! # Fact::Upstream::Contribution::Projection::Fold::Classify: derive one command dispatch class from typed facts
//!
//! ## Contract
//!
//! - `Fn(&mut Row::Command::Struct)`: sets the derived dispatch contract from
//!   the typed facts already folded onto the row: a route row owns native/relay
//!   execution; a `_workbench.*` id is the Sky relay; an ext-host API command
//!   is proxied to the extension host; an API target awaits the stock renderer;
//!   a manifest-contributed command is proxied to the extension host; other
//!   workbench source commands and the remainder are forwarded to the stock
//!   renderer.
//!
//! ## Limits
//!
//! - No command id lists or prefixes are consulted beyond the documented
//!   `_workbench.` relay and typed derivations.

/// Classifies one command row from the typed facts already folded onto it: a
/// route row owns native/relay execution; a `_workbench.*` id is the Sky
/// relay; an ext-host API command (`oxc:APICommand`) is proxied to the
/// extension host; an API target (`oxc:APICommandTarget`) awaits the stock
/// renderer; a manifest-contributed command is proxied to the extension host;
/// other workbench source commands are forwarded to the stock renderer; and
/// anything left is forwarded to the stock renderer by default. No command id
/// lists or prefixes are consulted.
pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(
	Row: &mut Row::Command::Struct,
) {
	let Api_Command =
		Row.Derivations.iter().any(|Each| Each == "oxc:APICommand");

	let Api_Target =
		Row.Derivations.iter().any(|Each| Each == "oxc:APICommandTarget");

	let Ext_Host_Module =
		Row.Modules.iter().any(|Each| Each.contains("/workbench/api/"));

	if Row.Routed {
		if Row.State == "Refused" {
			Set_Dispatch::Fn(
				Row,
				"Route",
				"Disabled",
				"Disabled",
				"None",
				"route-state-refused",
			);

			return;
		}

		let Relay_Route = Row.Capability == "CommandRelay"
			|| Row.Route_Owner == "Sky"
			|| Row.Handler_Key == "Relay";

		let Owner = if Row.Route_Owner == "Mountain" {
			"Mountain"
		} else {
			"StockRenderer"
		};

		let Dispatch = if Relay_Route { "Relay" } else { "Native" };

		Set_Dispatch::Fn(Row, "Route", Owner, Dispatch, "Reply", "");

		return;
	}

	if Row.ID.starts_with("_workbench.") {
		Set_Dispatch::Fn(
			Row,
			"Workbench",
			"StockRenderer",
			"Relay",
			"Reply",
			"",
		);
	} else if Api_Command {
		Set_Dispatch::Fn(
			Row,
			"ExtHostAPI",
			"ExtHost",
			"ExtHostProxy",
			"Reply",
			"",
		);
	} else if Api_Target {
		Set_Dispatch::Fn(
			Row,
			"Workbench",
			"StockRenderer",
			"AwaitedRenderer",
			"Reply",
			"",
		);
	} else if !Row.Manifest_Owners.is_empty() {
		Set_Dispatch::Fn(
			Row,
			"Extension",
			"ExtHost",
			"ExtHostProxy",
			"Reply",
			"",
		);
	} else if Ext_Host_Module {
		Set_Dispatch::Fn(
			Row,
			"ExtHostAPI",
			"ExtHost",
			"ExtHostProxy",
			"Reply",
			"",
		);
	} else if !Row.Modules.is_empty() {
		Set_Dispatch::Fn(
			Row,
			"Workbench",
			"StockRenderer",
			"ForwardRenderer",
			"None",
			"",
		);
	} else {
		Set_Dispatch::Fn(
			Row,
			"Reference",
			"StockRenderer",
			"ForwardRenderer",
			"None",
			"",
		);
	}
}

use super::{super::Row, Set_Dispatch};
