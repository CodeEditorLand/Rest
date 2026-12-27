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
//! - It tries `await import(workbenchUrl)` first, then `import(workbenchUrl)`,
//!   then a whitespace-tolerant scan for `import ( workbenchUrl )` so a
//!   reformatted compiled entry still follows its workbench main.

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

	// Formatting-tolerant fallback: `import`, optional whitespace, `(`,
	// optional whitespace, `workbenchUrl`, optional whitespace, `)`. The
	// preceding `await` (if any) is outside the replaced span and stays.
	match Find_Computed(Text) {
		Some((Start, End)) => {
			let mut Out = String::with_capacity(
				Text.len() - (End - Start) + Target.len() + 10,
			);

			Out.push_str(&Text[..Start]);

			Out.push_str(&format!("import(\"{Target}\")"));

			Out.push_str(&Text[End..]);

			Ok(Out)
		},

		None => bail!("computed workbench import `workbenchUrl` was not found"),
	}
}

/// The byte span of the first `import ( workbenchUrl )` call, tolerating
/// whitespace around the parentheses and the argument.
fn Find_Computed(Text:&str) -> Option<(usize, usize)> {
	let Bytes = Text.as_bytes();

	let Argument = "workbenchUrl";

	let mut At = 0usize;

	while let Some(Offset) = Text[At..].find("import") {
		let Start = At + Offset;

		let mut Cursor = Start + "import".len();

		while Cursor < Bytes.len() && Bytes[Cursor].is_ascii_whitespace() {
			Cursor += 1;
		}

		if Bytes.get(Cursor) != Some(&b'(') {
			At = Start + 1;

			continue;
		}

		Cursor += 1;

		while Cursor < Bytes.len() && Bytes[Cursor].is_ascii_whitespace() {
			Cursor += 1;
		}

		if !Text[Cursor..].starts_with(Argument) {
			At = Start + 1;

			continue;
		}

		Cursor += Argument.len();

		while Cursor < Bytes.len() && Bytes[Cursor].is_ascii_whitespace() {
			Cursor += 1;
		}

		if Bytes.get(Cursor) != Some(&b')') {
			At = Start + 1;

			continue;
		}

		return Some((Start, Cursor + 1));
	}

	None
}

use anyhow::{Result, bail};

#[cfg(test)]
mod tests {
	use super::Fn;

	#[test]
	fn rewrites_exact_and_reformatted_computed_imports() {
		for Text in [
			"const result = await import(workbenchUrl);",
			"const result = await import( workbenchUrl );",
			"const result = await import(workbenchUrl );",
		] {
			let Next = Fn(Text, "../main.js").expect("rewritten");

			assert!(
				Next.contains("import(\"../main.js\")"),
				"{Text} -> {Next}"
			);

			assert!(!Next.contains("workbenchUrl"), "{Text} -> {Next}");
		}
	}

	#[test]
	fn missing_computed_import_is_refused() {
		assert!(
			Fn("const result = await import(otherUrl);", "../main.js").is_err()
		);
	}
}
