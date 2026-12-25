//! # Fact::Upstream::RouteShell::Pointer: the Sky file this collector reads
//!
//! ## Contract
//!
//! - `Const: &str`: the Land-relative path
//!   `Element/Sky/Source/Shell/RouteShell/Value/ShellTable.ts`, used as the
//!   origin prefix of every reflected row.
//! - `MUST` name the real file: the origin string is checked against it.
//!
//! ## Limits
//!
//! - Does not check that the file exists; `Fn` reads it and fails with `Err`
//!   when it is absent.

/// The Land-relative path of the Sky file this collector reads.
pub const Const:&str =
	"Element/Sky/Source/Shell/RouteShell/Value/ShellTable.ts";
