//! # Fact::Declaration::Services: the service identifiers VSCode declares, read from its source
//!
//! ## Contract
//!
//! - `From(<Text>, <Program>) -> (Vec<Store::Contract::Service::Type>,
//!   BBTreeSet<String>)`: every `createDecorator<T>('id')` binding with id,
//!   symbol, type, line and resolution evidence, plus the referenced identifier
//!   names.
//! - `From_With(<Text>, <Program>, &[Store::Knowledge::FactKind::Type])`: the
//!   same with the caller's declared fact kinds, so a per-file scan does not
//!   rebuild the table.
//! - `Side_Of(<Module>) -> String`: `browser` for `/browser/`, `node` for
//!   `/node/`, `both` for `/common/`, else `unknown`.
//! - `MUST` take service rows from the generic `Fact::Analysis::Match` walk
//!   filtered to `ID == "Services"` (mechanism: `Kinds::Defaults` + filter).
//! - `MUST` resolve a file-local string constant passed as the first
//!   `createDecorator` argument (`const ID = 'diagnosticsService'; const
//!   IDiagnosticsService = createDecorator<IDiagnosticsService>(ID);`) through
//!   the `Consts` table (mechanism: `Fact::Analysis::Match::Extract::Key::Fn`).
//! - Refuses a `createDecorator` call whose first argument is neither a string
//!   literal nor a file-local string constant as a service id (mechanism:
//!   `Fact::Analysis::Match` key extraction).
//! - Refuses a module path outside the three directory conventions as a guessed
//!   side: it returns `unknown` (mechanism: `match`/else).
//!
//! ## Limits
//!
//! - Does not filter test fixtures: a `createDecorator('A')` in a test file is
//!   collected like any other.
//! - Leaves `Module`, `Side` and `SourceSHA256` empty or `None` for the scan to
//!   fill; `Dependents` starts at 0.
//! - `Side_Of` is a directory convention, not a proof of runtime side.
//!
//! Because: hand-written service lists duplicate what the source states, and a
//! text scan cannot tell a declaration from a comment or string; OXC answers
//! from the AST.

pub mod From;

pub mod From_With;

pub mod Names_Collector;

pub mod Side_Of;
