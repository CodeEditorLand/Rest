//! # Bundle::ResourceTable::Materialize: the one resource materializer
//!
//! ## Contract
//!
//! - `Bytes(<Row>, <Source_Root>) -> Result<Vec<u8>>`: produces the bytes one
//!   row materializes. `constant` rows carry their destination as the generated
//!   value; every other mode reads the source file (absolute `Source`, or
//!   `Source_Root` joined with the row's tree-relative `Source`) through the
//!   shared `Hosted::File::Port::Local` adapter. NLS bundles, codicons, fonts,
//!   themes and webview assets are read the same way; the owners that generate
//!   those variants write the source file before this stage runs.
//! - `Fn(&Table, <Source_Root>, <Destination_Root>) -> Result<Vec<Outcome>>`:
//!   validates the table, then writes every `disk` and `embed` row to
//!   `Destination_Root/<Destination>` through `Hosted::File::WriteAtomicBytes`
//!   when the bytes differ and skips an unchanged destination. `Outcome`
//!   records `Written`/`Skipped` and the byte length. `includeBytes`,
//!   `includeString` and `constant` rows are not files under the destination
//!   root: `Rust` emits them as generated Rust constants.
//! - `Rust(&Table, <Path>) -> Result<()>`: writes `Render::Rust` through
//!   `Hosted::File::WriteAtomic`, skipping identical bytes.
//! - `Runtime(<Path>) -> Result<()>`: writes `Render::Runtime` (the generated
//!   per-host Rust path constants) through `Hosted::File::WriteAtomic`,
//!   skipping identical bytes.
//! - Refuses a validation, read or write failure as `Err` (mechanism:
//!   `anyhow`).
//!
//! ## Limits
//!
//! - `Fn` copies bytes only; it does not transform a codicon stylesheet or
//!   generate an NLS bundle. Those variants are produced by their existing
//!   owners (Rest `NLS`, Rest `Extension::Webview`) and arrive as the row's
//!   source bytes.
//! - Atomicity is per file through the shared atomic writer; no fsync of the
//!   parent directory.
//! - A destination that already holds the same bytes keeps its mtime; a changed
//!   destination is replaced atomically.

/// How one materialized row settled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
	/// The destination was written from the row's bytes.
	Written {
		/// Destination relative to the materialization root.
		Destination:String,

		/// Byte length written.
		Bytes:u64,
	},

	/// The destination already held the same bytes.
	Skipped {
		/// Destination relative to the materialization root.
		Destination:String,

		/// Byte length already present.
		Bytes:u64,
	},
}

/// Produce the bytes one resource row materializes.
pub fn Bytes(Row:&Row, Source_Root:&Path) -> Result<Vec<u8>> {
	if Row.Mode == Mode::Constant {
		return Ok(Row.Destination.as_bytes().to_vec());
	}

	let Source = if Path::new(&Row.Source).is_absolute() {
		PathBuf::from(&Row.Source)
	} else {
		Source_Root.join(&Row.Source)
	};

		let Port = Local::Struct::New();

		Port.Read(&Source).map_err(|Each| {
			anyhow!(
				"resource materialize read {} ({}): {Each}",
			Row.Destination,
			Source.display()
		)
	})
}

/// Materialize every file-backed row of one table under `Destination_Root`.
pub fn Fn(
	Table:&Table,

	Source_Root:&Path,

	Destination_Root:&Path,
) -> Result<Vec<Outcome>> {
	super::Validate::Fn(Table)?;

	let mut Outcomes:Vec<Outcome> = Vec::with_capacity(Table.Rows.len());

	let Port = Local::Struct::New();

	for Row in &Table.Rows {
		match Row.Mode {
			Mode::Disk | Mode::Embed => {
				let Bytes = Bytes(Row, Source_Root)?;

				let At = Destination_Root.join(&Row.Destination);

				let Length = Bytes.len() as u64;

				if Port.Read(&At).ok().as_deref() == Some(Bytes.as_slice())
				{
					Outcomes.push(Outcome::Skipped {
						Destination:Row.Destination.clone(),

						Bytes:Length,
					});

					continue;
				}

				Hosted::File::WriteAtomicBytes::Fn(&At, &Bytes).map_err(
					|Each| {
						anyhow!(
							"resource materialize write {}: {Each}",
							At.display()
						)
					},
				)?;

				Outcomes.push(Outcome::Written {
					Destination:Row.Destination.clone(),

					Bytes:Length,
				});
			},

			Mode::Include_Bytes | Mode::Include_String | Mode::Constant => {},
		}
	}

	Ok(Outcomes)
}

/// Write the generated Rust table and include constants for `Table`.
pub fn Rust(Table:&Table, At:&Path) -> Result<()> {
	Write_If_Changed(At, &super::Render::Rust(Table))
}

/// Write the generated per-host runtime path constants.
pub fn Runtime(At:&Path) -> Result<()> {
	Write_If_Changed(At, &super::Render::Runtime::Fn())
}

/// Write `Text` atomically only when the file's bytes differ.
fn Write_If_Changed(At:&Path, Text:&str) -> Result<()> {
	if std::fs::read_to_string(At).ok().as_deref() == Some(Text) {
		return Ok(());
	}

	Hosted::File::WriteAtomic::Fn(At, Text).map_err(|Each| {
		anyhow!("resource materialize write {}: {Each}", At.display())
	})
}

use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};

use Hosted::File::Port::{Local, Provider};
use Hosted::File::Port::Provider::Trait as _;

use super::Model::{Mode, Row, Table};
