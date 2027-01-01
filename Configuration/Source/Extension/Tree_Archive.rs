//! # Extension::Tree_Archive: canonical extension tree archive codec
//!
//! ## Contract
//!
//! - `Encode(Magic, Files) -> Vec<u8>`: encodes sorted `(relative path, bytes)`
//!   pairs as `Magic`, little-endian file count, then for each file its
//!   little-endian `u32` path length, UTF-8 path, little-endian `u64` byte
//!   length and bytes.
//! - `Decode(Magic, Bytes) -> Option<Vec<(String, Vec<u8>)>>`: accepts only a
//!   complete archive with the exact `Magic`, at most 1,000,000 files, path
//!   lengths `1..=4096`, safe relative paths and no trailing bytes.
//! - `Tag(Root) -> Result<String, String>`: SHA-256 over every non-test `.rs`
//!   file below `Root`; `Ok("-")` when absent or empty and `Err` when a
//!   directory, entry, metadata or file read fails. Each file is streamed in
//!   bounded chunks through `Hosted::Digest::Stream::Read` and folded into one
//!   `Hosted::Digest::Stream::DigestStream` without buffering the file or material.
//! - `Safe_Relative(Relative) -> bool`: non-empty forward-slash relative path
//!   with no root, `.`/`..` segment, backslash, drive colon or NUL.
//!
//! ## Limits
//!
//! - Each extension tree family passes its own `Magic`; the archive layout is
//!   otherwise identical.

use std::path::Path;

/// Encode sorted `(relative path, bytes)` pairs under one archive magic.
pub fn Encode(Magic:&[u8], Files:&[(String, Vec<u8>)]) -> Vec<u8> {

	let mut Out = Vec::new();

	Out.extend_from_slice(Magic);

	Out.extend_from_slice(&(Files.len() as u32).to_le_bytes());

	for (Relative, Bytes) in Files {
		Out.extend_from_slice(&(Relative.len() as u32).to_le_bytes());

		Out.extend_from_slice(Relative.as_bytes());

		Out.extend_from_slice(&(Bytes.len() as u64).to_le_bytes());

		Out.extend_from_slice(Bytes);
	}

	Out
}

/// Decode a canonical archive, rejecting malformed, truncated or unsafe
/// contents.
pub fn Decode(Magic:&[u8], Bytes:&[u8]) -> Option<Vec<(String, Vec<u8>)>> {

	if !Bytes.starts_with(Magic) {
		return None;
	}

	let mut At = Magic.len();

	let Count = Read_U32(Bytes, &mut At)? as usize;

	if Count > 1_000_000 {
		return None;
	}

	let mut Files = Vec::with_capacity(Count);

	for _ in 0..Count {
		let Path_Len = Read_U32(Bytes, &mut At)? as usize;

		if Path_Len == 0 || Path_Len > 4096 {
			return None;
		}

		let End = At.checked_add(Path_Len)?;

		let Relative =
			std::str::from_utf8(Bytes.get(At..End)?).ok()?.to_string();

		At = End;

		if !Safe_Relative(&Relative) {
			return None;
		}

		let Data_Len = usize::try_from(Read_U64(Bytes, &mut At)?).ok()?;

		let End = At.checked_add(Data_Len)?;

		let Data = Bytes.get(At..End)?.to_vec();

		At = End;

		Files.push((Relative, Data));
	}

	if At != Bytes.len() {
		return None;
	}

	Some(Files)
}

/// Digest of every `.rs` file under `Root`, skipping `Test`/`Tests` trees;
/// `Ok("-")` when absent or empty; `Err` when a read fails.
pub fn Tag(Root:&Path) -> Result<String, String> {

	let mut Files = Vec::new();

	if let Err(Why) = Hosted::Cache::Collect_Sources::Fn(Root, Root, &mut Files)

	{
		let Absent = std::fs::metadata(Root)
			.err()
			.is_some_and(|Error| Error.kind() == std::io::ErrorKind::NotFound);

		if !Absent {
			return Err(Why);
		}

		Files.clear();
	}

	Files.sort();

	let mut Hasher = Hosted::Digest::Stream::DigestStream::New();

	let mut Any = false;

	for Relative in &Files {
		let At = Root.join(Relative);

		let (SHA256, _) = Hosted::Digest::Stream::Read(&At)
			.map_err(|Why| format!("{}: {Why}", At.display()))?;

		Hasher.Update(Relative.as_bytes());

		Hasher.Update(&[0]);

		Hasher.Update(SHA256.as_bytes());

		Hasher.Update(b"\n");

		Any = true;
	}

	if !Any {
		Ok(String::from("-"))
	} else {
		Ok(Hasher.Finish())
	}
}

/// Whether `Relative` is a safe forward-slash relative path: no root, no
/// parent/current segments, no backslash, drive colon or NUL.
pub fn Safe_Relative(Relative:&str) -> bool {

	if Relative.is_empty()

		|| Relative.starts_with('/')

		|| Relative.contains('\\')

		|| Relative.contains('\0')

	{
		return false;
	}

	Relative.split('/').all(|Part| {
		!Part.is_empty() && Part != "." && Part != ".." && !Part.contains(':')
	})
}

/// Read a little-endian `u32`, advancing `At`.
fn Read_U32(Bytes:&[u8], At:&mut usize) -> Option<u32> {

	let End = (*At).checked_add(4)?;

	let Slice = Bytes.get(*At..End)?;

	*At = End;

	Some(u32::from_le_bytes([Slice[0], Slice[1], Slice[2], Slice[3]]))
}

/// Read a little-endian `u64`, advancing `At`.
fn Read_U64(Bytes:&[u8], At:&mut usize) -> Option<u64> {

	let End = (*At).checked_add(8)?;

	let Slice = Bytes.get(*At..End)?;

	*At = End;

	Some(u64::from_le_bytes([
		Slice[0], Slice[1], Slice[2], Slice[3], Slice[4], Slice[5], Slice[6],

		Slice[7],
	]))
}

#[cfg(test)]
mod Tests;
