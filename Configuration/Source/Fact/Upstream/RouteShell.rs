//! # Fact::Upstream::RouteShell: the Sky shell variants projected from the canonical shell table
//!
//! ## Contract
//!
//! - Declares the leaves: `Fn` (projects
//!   `Common::Domain::RouteShell::Table::Const` into
//!   `Common::RouteShell::Row::Row`) and `Write` (publishes the rows into
//!   `Target/Knowledge.redb`).
//! - `Fn() -> Result<Vec<Row>, String>`: projects every canonical shell row
//!   with `Variant`, `Page`, `RouteID`, `Routes`, `Boot`, `PackName`, `Desktop`
//!   (the embedder derived from the route's `Shape.Shell`: `desktop` for
//!   `Electron`/`Tauri`, else `browser`) and `Origin`
//!   (`Common::Domain::RouteShell::Table::Const#<Variant>`).
//! - `MUST` project from the one canonical Common owner; no first-party
//!   TypeScript is parsed or mirrored (mechanism: the Common tables are the
//!   only input).
//! - `MUST` keep declaration order (mechanism: iterate `Table::Const`).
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

pub mod Fn;

pub mod Write;
