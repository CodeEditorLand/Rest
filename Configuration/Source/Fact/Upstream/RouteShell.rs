//! # Fact::Upstream::RouteShell: the Sky shell variants mapped onto Wind's routes
//!
//! ## Contract
//!
//! - Declares the leaves: `Pointer` (the Sky file), `CatalogPointer` (Wind's
//!   route catalog), `Resolve` (a relative path), `Catalog` (the catalog read),
//!   `Shapes` (its id-to-shell map), `Embedder` (the `Desktop` column), `Key`
//!   (a property key name), `Argument` (`Literal` and `Routes`), `Text` and
//!   `Boolean` (expression cells), `From` (a parsed program), `Rows` (a
//!   `ShellTable` object), `Row` (one `Row(...)` call) and `Write` (the JSON
//!   table).
//! - `Fn(<Sky path>) -> Result<Vec<Row>, String>`: reads the two upstream
//!   files, parses them with OXC and reflects every `ShellTable` row into
//!   `Common::RouteShell::Row::Row`: `Variant`, `Page`, `RouteID`, `Routes`,
//!   `Boot`, `PackName`, `Desktop` (the embedder derived from the route's
//!   `Shape.Shell`: `desktop` for `Electron`/`Tauri`, else `browser`) and
//!   `Origin` (`Element/Sky/Source/Shell/RouteShell/Value/ShellTable.ts:<line>`
//!   of the declaring `Row(...)` call).
//! - `MUST` carry the origin of every row so a consumer can point back to the
//!   upstream `ShellTable` entry (mechanism: `Origin`).
//! - `MUST` keep declaration order (mechanism: iterate the object properties in
//!   source order).
//! - Refuses a malformed row by skipping it (mechanism: `Option`/`continue`),
//!   never by guessing; refuses an unreadable or unparsable file with `Err`.
//!
//! ## Limits
//!
//! - Reads only top-level `ShellTable` and `RouteCatalog` object literals;
//!   spreads, computed keys and imported rows are not followed.
//! - `RouteShell.ts` lies outside Rest's pinned VS Code source scan, so this
//!   collector runs as a side pass from `CLI::Run::Inspect::Fact::Fn`, not from
//!   `Fact::Scan`.
//!
//! Because: Sky owns the shell-to-route mapping and Wind owns the route shapes;
//! reflecting both keeps Rest from hand-writing a second table.

pub mod Fn;

pub mod Record;

pub mod Shape;

pub mod Source;

pub mod Write;
