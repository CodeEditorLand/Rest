//! # Fact::Upstream::Contribution::Projection::Fold::Validate_Dispatch: validate derived dispatch rows
//!
//! ## Contract
//!
//! - `Fn(&[Row::Command::Struct], &BBTreeSet<String>, &mut Vec<Finding>)`:
//!   reports closed classification values, handler keys, reply/owner/state
//!   consistency, unique ids and completeness against the typed catalog ids
//!   as `Error` findings.
//!
//! ## Limits
//!
//! - Findings are reported only; `Write` and `Check` decide refusal.

/// Validates the derived dispatch rows: closed classification values, handler
/// keys, reply/owner/state consistency, unique ids and completeness against
/// the typed catalog ids. Every failure is an `Error` finding, so `Write` and
/// `Check` refuse an incomplete or unclassified projection instead of emitting
/// an unknown cell.
pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(
	Commands: &[Row::Command::Struct],

	Catalog_IDs: &BBTreeSet<String>,

	Findings: &mut Vec<Finding>,
) {
	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

	for Row in Commands {
		if !Seen.insert(Row.ID.as_str()) {
			Push::Fn(
				Findings,
				"Error",
				"DuplicateCommandDispatch",
				format!("command `{}` has more than one dispatch row", Row.ID),
				Some(Row.ID.clone()),
			);
		}

		if !matches!(Row.Side.as_str(), "browser" | "node" | "both" | "unknown")
		{
			Push::Fn(
				Findings,
				"Error",
				"UnknownCommandSide",
				format!("command `{}` has unknown side `{}`", Row.ID, Row.Side),
				Some(Row.ID.clone()),
			);
		}

		if !matches!(
			Row.Source.as_str(),
			"Route" | "Extension" | "ExtHostAPI" | "Workbench" | "Reference"
		) {
			Push::Fn(
				Findings,
				"Error",
				"UnknownCommandSource",
				format!(
					"command `{}` has unknown source `{}`",
					Row.ID, Row.Source
				),
				Some(Row.ID.clone()),
			);
		}

		if !matches!(
			Row.Owner.as_str(),
			"StockRenderer" | "Mountain" | "ExtHost" | "Disabled"
		) {
			Push::Fn(
				Findings,
				"Error",
				"UnknownCommandOwner",
				format!(
					"command `{}` has unknown owner `{}`",
					Row.ID, Row.Owner
				),
				Some(Row.ID.clone()),
			);
		}

		if !matches!(
			Row.Dispatch.as_str(),
			"Native"
				| "Relay"
				| "ForwardRenderer"
				| "AwaitedRenderer"
				| "ExtHostProxy"
				| "Disabled"
				| "Discard"
		) {
			Push::Fn(
				Findings,
				"Error",
				"UnknownCommandDispatch",
				format!(
					"command `{}` has unknown dispatch `{}`",
					Row.ID, Row.Dispatch
				),
				Some(Row.ID.clone()),
			);
		}

		if !matches!(Row.Reply.as_str(), "Reply" | "None") {
			Push::Fn(
				Findings,
				"Error",
				"UnknownCommandReply",
				format!(
					"command `{}` has unknown reply `{}`",
					Row.ID, Row.Reply
				),
				Some(Row.ID.clone()),
			);
		}

		if Row.Dispatch == "Native" {
			if !Row.Routed {
				Push::Fn(
					Findings,
					"Error",
					"NativeCommandWithoutRoute",
					format!(
						"command `{}` is native without a route row",
						Row.ID
					),
					Some(Row.ID.clone()),
				);
			}

			if Row.Handler_Key.is_empty() {
				Push::Fn(
					Findings,
					"Error",
					"NativeCommandWithoutHandler",
					format!("native command `{}` has no handler key", Row.ID),
					Some(Row.ID.clone()),
				);
			}
		}

		if Row.Dispatch == "Relay" && Row.Handler_Key.is_empty() {
			Push::Fn(
				Findings,
				"Error",
				"RelayCommandWithoutHandler",
				format!("relay command `{}` has no handler key", Row.ID),
				Some(Row.ID.clone()),
			);
		}

		if Row.Routed
			&& !matches!(Row.Dispatch.as_str(), "Native" | "Relay" | "Disabled")
		{
			Push::Fn(
				Findings,
				"Error",
				"RoutedCommandNotNativeOrRelay",
				format!(
					"routed command `{}` has dispatch `{}`",
					Row.ID, Row.Dispatch
				),
				Some(Row.ID.clone()),
			);
		}

		if Row.Dispatch == "Disabled" {
			if Row.Owner != "Disabled" || Row.Reason.is_empty() {
				Push::Fn(
					Findings,
					"Error",
					"DisabledCommandWithoutReason",
					format!(
						"disabled command `{}` needs owner Disabled and a reason",
						Row.ID
					),
					Some(Row.ID.clone()),
				);
			}
		} else if Row.Owner == "Disabled" {
			Push::Fn(
				Findings,
				"Error",
				"DisabledOwnerWithoutDisabledDispatch",
				format!(
					"command `{}` has owner Disabled without dispatch Disabled",
					Row.ID
				),
				Some(Row.ID.clone()),
			);
		}

		let Reply_Expected = matches!(
			Row.Dispatch.as_str(),
			"Native" | "Relay" | "AwaitedRenderer" | "ExtHostProxy"
		);

		if (Row.Reply == "Reply") != Reply_Expected {
			Push::Fn(
				Findings,
				"Error",
				"ReplyDispatchMismatch",
				format!(
					"command `{}` dispatch `{}` with reply `{}`",
					Row.ID, Row.Dispatch, Row.Reply
				),
				Some(Row.ID.clone()),
			);
		}
	}

	let Known: BBTreeSet<&str> =
		Commands.iter().map(|Each| Each.ID.as_str()).collect();

	for ID in Catalog_IDs {
		if !Known.contains(ID.as_str()) {
			Push::Fn(
				Findings,
				"Error",
				"MissingCatalogCommand",
				format!("catalog command `{ID}` has no dispatch row"),
				Some(ID.clone()),
			);
		}
	}
}

use bbtree::unsync::BBTreeSet;

use super::super::super::ConfigurationModel::Finding;

use super::super::Row;

use super::Push;
