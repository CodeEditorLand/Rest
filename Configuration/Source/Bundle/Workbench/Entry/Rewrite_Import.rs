//! # Bundle::Workbench::Entry::Rewrite_Import: literal relative import
//!
//! ## Contract
//!
//! - `Fn(&str, &str) -> Result<String>`: replaces the computed workbench import
//!   with a literal relative import.
//! - Refuses a source without `workbenchUrl` as `Err` (mechanism: `bail!`).
//!
//! ## Limits
//!
//! - It tries `await import(workbenchUrl)` first, then `import(workbenchUrl)`.

/// Replace the computed workbench import with a literal relative import.
pub(in crate::Bundle::Workbench) fn Fn(
	Text:&str,

	Target:&str,
) -> Result<String> {

	let Literal = format!("await import(\"{Target}\")");

	let Next = Text.replace("await import(workbenchUrl)", &Literal);

	if Next != Text {
		return Ok(Next);
	}

	let Next =
		Text.replace("import(workbenchUrl)", &format!("import(\"{Target}\")"));

	if Next != Text {
		return Ok(Next);
	}

	bail!("computed workbench import `workbenchUrl` was not found");
}

use anyhow::{Result, bail};
