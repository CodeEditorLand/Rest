//! # Fact::Upstream::RouteShell::Fn: project the canonical shell table rows
//!
//! ## Contract
//!
//! - `Fn() -> Result<Vec<Row>, String>`: projects every canonical
//!   `Common::Domain::RouteShell::Table::Const` row into
//!   `Common::RouteShell::Row::Row`: `Variant`, `Page`, `RouteID`, `Routes`,
//!   `Boot`, `PackName`, `Desktop` (the embedder derived from the route's
//!   `Shape.Shell`: `desktop` for `Electron`/`Tauri`, else `browser`) and
//!   `Origin` (`Common::Domain::RouteShell::Table::Const#<Variant>`).
//! - `MUST` project from the one canonical Common owner; no first-party
//!   TypeScript is parsed or mirrored.
//! - `MUST` keep declaration order (mechanism: iterate `Table::Const`).
//! - Refuses an invalid route or shell table with `Err`.
//!
//! ## Limits
//!
//! - `RouteShell.ts` lies outside Rest's pinned VS Code source scan, so this
//!   collector runs as a side pass from `CLI::Run::Inspect::Fact::Fn`, not from
//!   `Fact::Scan`.
//!
//! Because: Sky owns the shell-to-route mapping and Wind owns the route shapes;
//! projecting the canonical Common tables keeps Rest from parsing first-party
//! TypeScript or hand-writing a second table.

/// Project the canonical shell table rows.
pub fn Fn() -> Result<Vec<Common::RouteShell::Row::Row>, String> {
	Common::Domain::Route::Routes::Validate::Fn()?;

	Common::Domain::RouteShell::Table::Validate()?;

	Ok(Common::Domain::RouteShell::Table::Const
		.iter()
		.map(|Row| {
			let Shell = Common::Domain::Route::Routes::Find::Fn(Row.RouteID)
				.map(|Each| Each.Shell);

			let Desktop = match Shell {
				Some("Electron") | Some("Tauri") => String::from("desktop"),

				_ => String::from("browser"),
			};

			Common::RouteShell::Row::Row {
				Variant: Row.Variant.to_string(),

				Page: Row.Page.to_string(),

				RouteID: Row.RouteID.to_string(),

				Routes: Row
					.Routes
					.iter()
					.map(|Each| (*Each).to_string())
					.collect(),

				Boot: Row.Boot,

				PackName: Row.PackName.to_string(),

				Desktop,

				Origin: format!(
					"Common::Domain::RouteShell::Table::Const#{}",
					Row.Variant
				),
			}
		})
		.collect())
}
