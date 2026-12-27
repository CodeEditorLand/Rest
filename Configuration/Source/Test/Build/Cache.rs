//! # Test::Build::Cache: content-addressed compile cache for upstream test modules
//!
//! ## Contract
//!
//! - `Dir_Under_Out`: the cache directory below `<Out>`
//!   (`vs/land-test/.cache/compile`), inside the disposable Rest staging tree;
//!   product packaging never selects it.
//! - `Key(<Config_Digest>, <Relative>, <Source>) -> String`: SHA-256 over the
//!   cache schema, the test compile config digest, the module's source path and
//!   its bytes. Any source edit, config change or policy-version bump changes
//!   the key; the key includes the path so two modules with identical bytes
//!   never share a cache object.
//! - `Load(<Out>, <Key>, <Destination>) -> Result<bool, String>`: verifies the
//!   cached metadata (`schema`, code SHA-256, map presence and map SHA-256),
//!   then restores the compiled module and its map to `Destination` (and its
//!   `.map` sibling). A missing, malformed or digest-mismatched cache record is
//!   a miss (`Ok(false)`), never an error and never trusted bytes.
//! - `Store(<Out>, <Key>, <Destination>) -> Result<(), String>`: records the
//!   just-compiled module and map through `Hosted::File::WriteAtomic::Fn` so a
//!   reader never sees a half-written cache object.
//! - `MUST` be deterministic: the cache changes only whether OXC runs, never
//!   the bytes written to `Destination`.
//!
//! ## Limits
//!
//! - The cache lives inside the Rest tree being staged. It is reusable when the
//!   staging root is seeded additively or the stage is called directly; a clean
//!   `Rest Server` run rebuilds the tree and starts with a cold cache.
//! - No eviction: the directory is discarded with the disposable tree. Old keys
//!   are inert.
//! - Only compiled TypeScript modules are cached; carried fixtures are copied
//!   by `Server::Carry::Fn` / explicit fixture carry and hashed by the
//!   artifact.

use std::path::Path;

/// Cache schema tag mixed into every key and metadata record.
pub const Schema:u32 = 1;

/// Directory below `<Out>` holding cached compile objects.
pub const Dir_Under_Out:&str = "vs/land-test/.cache/compile";

/// Content-addressed key for one module compile.
pub fn Key(Config_Digest:&str, Relative:&str, Source:&[u8]) -> String {
	let mut Material:Vec<u8> = Vec::new();

	for Part in [
		b"land-test-compile/1".as_slice(),
		Config_Digest.as_bytes(),
		Relative.as_bytes(),
		Source,
	] {
		Material.extend_from_slice(&(Part.len() as u64).to_le_bytes());

		Material.extend_from_slice(Part);
	}

	Hosted::Digest::Bytes::Fn(&Material)
}

/// Restore a verified cache object to `Destination`; `Ok(false)` is a miss.
pub fn Load(Out:&str, Key:&str, Destination:&Path) -> Result<bool, String> {
	let Directory = Path::new(Out).join(Dir_Under_Out);

	let Code_Path = Directory.join(format!("{Key}.js"));

	let Map_Path = Directory.join(format!("{Key}.map"));

	let Meta_Path = Directory.join(format!("{Key}.json"));

	let Ok(Meta_Text) = std::fs::read_to_string(&Meta_Path) else {
		return Ok(false);
	};

	let Ok(Meta) = serde_json::from_str::<serde_json::Value>(&Meta_Text) else {
		return Ok(false);
	};

	if Meta.get("schema").and_then(serde_json::Value::as_u64)
		!= Some(Schema as u64)
	{
		return Ok(false);
	}

	let Ok(Code_Bytes) = std::fs::read(&Code_Path) else {
		return Ok(false);
	};

	if Hosted::Digest::Bytes::Fn(&Code_Bytes)
		!= Meta
			.get("codeSHA256")
			.and_then(serde_json::Value::as_str)
			.unwrap_or("")
	{
		return Ok(false);
	}

	let Map_Present =
		Meta.get("map").and_then(serde_json::Value::as_bool).unwrap_or(false);

	let Map_Bytes = match Map_Present {
		true => {
			match std::fs::read(&Map_Path) {
				Ok(Bytes) => Some(Bytes),

				Err(_) => return Ok(false),
			}
		},

		false => None,
	};

	if let Some(Bytes) = &Map_Bytes {
		if Hosted::Digest::Bytes::Fn(Bytes)
			!= Meta
				.get("mapSHA256")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("")
		{
			return Ok(false);
		}
	}

	if let Some(Parent) = Destination.parent() {
		std::fs::create_dir_all(Parent)
			.map_err(|Cause| format!("{}: {Cause}", Parent.display()))?;
	}

	std::fs::write(Destination, &Code_Bytes)
		.map_err(|Cause| format!("{}: {Cause}", Destination.display()))?;

	let Map_Target = format!("{}.map", Destination.display());

	match Map_Bytes {
		Some(Bytes) => {
			std::fs::write(&Map_Target, &Bytes)
				.map_err(|Cause| format!("{Map_Target}: {Cause}"))?;
		},

		None => {
			let _ = std::fs::remove_file(&Map_Target);
		},
	}

	Ok(true)
}

/// Record the just-compiled module and map in the cache.
pub fn Store(Out:&str, Key:&str, Destination:&Path) -> Result<(), String> {
	let Directory = Path::new(Out).join(Dir_Under_Out);

	let Code_Text = std::fs::read_to_string(Destination)
		.map_err(|Cause| format!("{}: {Cause}", Destination.display()))?;

	let Map_Path = format!("{}.map", Destination.display());

	let Map_Text = match std::fs::read_to_string(&Map_Path) {
		Ok(Text) => Some(Text),

		Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => None,

		Err(Why) => return Err(format!("{Map_Path}: {Why}")),
	};

	let Code_Path = Directory.join(format!("{Key}.js"));

	Hosted::File::WriteAtomic::Fn(&Code_Path, &Code_Text)?;

	let Map_Stored = Directory.join(format!("{Key}.map"));

	if let Some(Text) = &Map_Text {
		Hosted::File::WriteAtomic::Fn(&Map_Stored, Text)?;
	}

	let Meta = serde_json::json!({
		"codeSHA256": Hosted::Digest::Bytes::Fn(Code_Text.as_bytes()),
		"map": Map_Text.is_some(),
		"mapSHA256": Map_Text
			.as_ref()
			.map(|Each| Hosted::Digest::Bytes::Fn(Each.as_bytes()))
			.unwrap_or_default(),
		"schema": Schema,
	});

	let Meta_Text = format!(
		"{}\n",
		serde_json::to_string_pretty(&Meta)
			.map_err(|Cause| format!("test compile cache metadata: {Cause}"))?
	);

	Hosted::File::WriteAtomic::Fn(
		&Directory.join(format!("{Key}.json")),
		&Meta_Text,
	)
}
