//! # Extension::Builtin::Extract: unpack `extension/**` from a VSIX
//!
//! ## Contract
//!
//! - `Fn(&[u8], &Path, Option<&Value>) -> Result<usize, String>`: opens the
//!   archive in memory, writes every file whose name starts with `extension/`
//!   below `Destination` with that prefix removed, skips directory entries,
//!   and returns the number of files written.
//! - `MUST` refuse an entry that is empty after the prefix, contains a
//!   backslash or colon, or has an empty, `.` or `..` path segment, so no
//!   archive entry can escape `Destination` (mechanism: `Relative`).
//! - `MUST` inject `metadata` as the top-level `__metadata` field of the
//!   extracted `package.json` when the pin carries metadata, matching
//!   upstream's `jsonEditor({ __metadata: metadata })` step (mechanism:
//!   `Inject_Metadata`).
//! - Refuses an archive that is not a ZIP, lacks `extension/package.json`, or
//!   cannot be read or written as an error naming the cause.
//!
//! ## Limits
//!
//! - Only `extension/**` is extracted; `[Content_Types].xml`,
//!   `extension.vsixmanifest` and the package signature are intentionally
//!   omitted, as upstream's built-in extension sync does.
//! - File permissions and timestamps from the archive are not preserved;
//!   the extracted files are ordinary staged files.

/// Extract the `extension/**` entries of a VSIX into `Destination`.
pub fn Fn(
	Bytes:&[u8],

	Destination:&Path,

	Metadata:Option<&serde_json::Value>,
) -> Result<usize, String> {
	let mut Archive = zip::ZipArchive::new(std::io::Cursor::new(Bytes))
		.map_err(|Cause| format!("open VSIX archive: {Cause}"))?;

	let mut Files = 0usize;

	let mut Has_Package = false;

	for Index in 0..Archive.len() {
		let mut Entry = Archive
			.by_index(Index)
			.map_err(|Cause| format!("read archive entry {Index}: {Cause}"))?;

		let Raw = Entry
			.name()
			.map_err(|Cause| format!("read archive entry {Index} name: {Cause}"))?
			.to_string();

		if !Raw.starts_with("extension/") || Entry.is_dir() || Raw.ends_with('/')
		{
			continue;
		}

		let Relative = Relative(&Raw).ok_or_else(|| {
			format!("refusing unsafe VSIX entry '{Raw}'")
		})?;

		let Output = Destination.join(&Relative);

		if let Some(Parent) = Output.parent() {
			std::fs::create_dir_all(Parent).map_err(|Cause| {
				format!("create {}: {Cause}", Parent.display())
			})?;
		}

		let mut File = std::fs::File::create(&Output).map_err(|Cause| {
			format!("create {}: {Cause}", Output.display())
		})?;

		std::io::copy(&mut Entry, &mut File).map_err(|Cause| {
			format!("write {}: {Cause}", Output.display())
		})?;

		if Relative.as_path() == Path::new("package.json") {
			Has_Package = true;
		}

		Files += 1;
	}

	if !Has_Package {
		return Err(String::from(
			"VSIX archive has no extension/package.json",
		));
	}

	if let Some(Metadata) = Metadata {
		Inject_Metadata(&Destination.join("package.json"), Metadata)?;
	}

	Ok(Files)
}

/// Validate one `extension/...` archive name and return its safe relative
/// path with the `extension/` prefix removed.
fn Relative(Raw:&str) -> Option<PathBuf> {
	let Relative = Raw.strip_prefix("extension/")?;

	if Relative.is_empty()
		|| Relative.contains('\\')
		|| Relative.contains(':')
	{
		return None;
	}

	let mut Clean = PathBuf::new();

	for Part in Relative.split('/') {
		if Part.is_empty() || Part == "." || Part == ".." {
			return None;
		}

		Clean.push(Part);
	}

	Some(Clean)
}

/// Add the pin's gallery metadata to the extracted extension manifest.
fn Inject_Metadata(
	Manifest:&Path,

	Metadata:&serde_json::Value,
) -> Result<(), String> {
	let Text = std::fs::read_to_string(Manifest).map_err(|Cause| {
		format!("read {}: {Cause}", Manifest.display())
	})?;

	let mut Document:serde_json::Value =
		serde_json::from_str(&Text).map_err(|Cause| {
			format!("parse {}: {Cause}", Manifest.display())
		})?;

	let Some(Object) = Document.as_object_mut() else {
		return Err(format!("{} is not a JSON object", Manifest.display()));
	};

	Object.insert(String::from("__metadata"), Metadata.clone());

	let Written = serde_json::to_vec_pretty(&Document).map_err(|Cause| {
		format!("serialize {}: {Cause}", Manifest.display())
	})?;

	std::fs::write(Manifest, Written).map_err(|Cause| {
		format!("write {}: {Cause}", Manifest.display())
	})
}

use std::path::{Path, PathBuf};
