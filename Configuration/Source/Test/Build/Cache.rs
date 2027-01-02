//! # Test::Build::Cache: content-addressed compile cache for upstream test modules
//!
//! ## Contract
//!
//! - `Directory(Out) -> PathBuf`: the shared compile-cache directory for the
//!   workspace that owns `Out`, `Hosted::Cache::Layout::Directory(Out,
//!   Kind::Rest_Test_Compile)`
//!   (`<Hosted::Cache::Shared::Root(Out)>/rest-test-compile`, the main
//!   checkout's `Target/build-reactor/rest-test-compile` for linked worktrees,
//!   `LAND_SHARED_CACHE` overrides the shared base), so every worktree and
//!   agent of one checkout reuses compiled modules.
//! - `Key(<Config_Digest>, <Relative>, <Source>) -> String`: SHA-256 over the
//!   cache schema, the test compile config digest, the module's source path and
//!   its bytes. Any source edit, config change or policy-version bump changes
//!   the key; the key includes the path so two modules with identical bytes
//!   never share a cache object.
//! - `Load(<Out>, <Key>, <Destination>) -> Result<bool, String>`: reads the
//!   typed `Compiled` payload through `Hosted::Cache::Manager` under namespace
//!   `rest-test-compile`, producer `land-test-compile/<Schema>` and source
//!   digest `<Key>`. The shared manager validates the envelope schema, slot and
//!   full identity, so a missing, stale, foreign or corrupt entry is a miss
//!   (`Ok(false)`), never an error and never trusted bytes. The payload's
//!   code/map SHA-256 digests are re-verified before restoring `Destination`
//!   and its `.map` sibling.
//! - `Store(<Out>, <Key>, <Destination>) -> Result<(), String>`: records the
//!   just-compiled module and map as one typed `Compiled` entry through
//!   `Hosted::Cache::Manager::Write` (unique temp sibling then rename), so a
//!   reader never sees a half-written cache object.
//! - `MUST` be deterministic: the cache changes only whether OXC runs, never
//!   the bytes written to `Destination`.
//!
//! ## Limits
//!
//! - The cache lives in the shared cache base outside the disposable Rest
//!   staging tree, so a clean `Rest Server` run no longer discards it. Old keys
//!   are inert; `Store` runs the manager's guarded `Collect_Keeping` under the
//!   shared `LAND_REACTOR_REST_CACHE` limits (4096 entries, 30-day age, 512
//!   MiB) and the Rest build cache collection prunes the same root.
//! - Only compiled TypeScript modules are cached; carried fixtures are copied
//!   by `Server::Carry::Fn` / explicit fixture carry and hashed by the
//!   artifact.

use std::{fs, path::Path};

use Hosted::Cache::{
	Key::Key as Cache_Key,
	Limits::Limits,
	Manager::{Manager, Read},
	Policy::CachePolicyRow as Policy,
};
use serde::{Deserialize, Serialize};

/// Cache schema tag mixed into every key and metadata record.
pub const Schema: u32 = 1;

/// Shared directory holding cached compile objects for the workspace owning
/// `Out`.
pub fn Directory(Out: &str) -> std::path::PathBuf {
	Hosted::Cache::Layout::Directory(
		Path::new(Out),
		Hosted::Cache::Layout::Kind::Rest_Test_Compile,
	)
}

/// Cache namespace for compiled upstream test modules, derived from the one
/// cache-family layout owner.
pub const Namespace: &str =
	match Hosted::Cache::Layout::Kind::Rest_Test_Compile.Namespace() {
		Some(Value) => Value,

		None => "",
	};

/// One typed cache payload: compiled module text and optional source map.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Compiled {
	Code: String,

	Code_Digest: String,

	Map: Option<String>,

	Map_Digest: String,
}

/// Content-addressed key for one module compile.
pub fn Key(Config_Digest: &str, Relative: &str, Source: &[u8]) -> String {
	let mut Material: Vec<u8> = Vec::new();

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

/// Open the shared manager and typed key for one content-addressed entry.
fn Open(Out: &str, Key: &str) -> Option<(Manager, Cache_Key)> {
	let Root = Directory(Out);

	let Producer = format!("land-test-compile/{Schema}");

	let Entry_Key = Cache_Key::Of(Namespace, Key, &Producer, Key).ok()?;

	let Limits = Hosted::Cache::Layout::Limits(
		Hosted::Cache::Layout::Kind::Rest_Test_Compile,
	);

	Some((
		Manager::New(Root, Policy::Persistent().With_Limits(Limits)),
		Entry_Key,
	))
}

/// Restore a verified cache object to `Destination`; `Ok(false)` is a miss.
pub fn Load(Out: &str, Key: &str, Destination: &Path) -> Result<bool, String> {
	let Some((Manager, Entry_Key)) = Open(Out, Key) else {
		return Ok(false);
	};

	let Compiled = match Manager.Read::<Compiled>(&Entry_Key) {
		Read::Hit(Compiled) => Compiled,

		Read::Miss | Read::Stale | Read::Corrupt => return Ok(false),
	};

	if Hosted::Digest::Bytes::Fn(Compiled.Code.as_bytes())
		!= Compiled.Code_Digest
	{
		return Ok(false);
	}

	let Map_Bytes = match &Compiled.Map {
		Some(Map) => {
			if Hosted::Digest::Bytes::Fn(Map.as_bytes()) != Compiled.Map_Digest
			{
				return Ok(false);
			}

			Some(Map.as_bytes())
		},

		None => {
			if !Compiled.Map_Digest.is_empty() {
				return Ok(false);
			}

			None
		},
	};

	Hosted::File::Writes::WriteChangedBytes::Fn(Destination, Compiled.Code.as_bytes())
		.map_err(|Cause| format!("{}: {Cause}", Destination.display()))?;

	let Map_Target = format!("{}.map", Destination.display());

	match Map_Bytes {
		Some(Bytes) => {
			Hosted::File::Writes::WriteChangedBytes::Fn(
				std::path::Path::new(&Map_Target),
				Bytes,
			)
			.map_err(|Cause| format!("{Map_Target}: {Cause}"))?;
		},

		None => {
			let _ = fs::remove_file(&Map_Target);
		},
	}

	Ok(true)
}

/// Record the just-compiled module and map in the cache.
pub fn Store(Out: &str, Key: &str, Destination: &Path) -> Result<(), String> {
	let Code_Text = fs::read_to_string(Destination)
		.map_err(|Cause| format!("{}: {Cause}", Destination.display()))?;

	let Map_Path = format!("{}.map", Destination.display());

	let Map_Text = match fs::read_to_string(&Map_Path) {
		Ok(Text) => Some(Text),

		Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => None,

		Err(Why) => return Err(format!("{Map_Path}: {Why}")),
	};

	let Compiled = Compiled {
		Code_Digest: Hosted::Digest::Bytes::Fn(Code_Text.as_bytes()),

		Code: Code_Text,

		Map_Digest: Map_Text
			.as_ref()
			.map(|Each| Hosted::Digest::Bytes::Fn(Each.as_bytes()))
			.unwrap_or_default(),

		Map: Map_Text,
	};

	let Some((Manager, Entry_Key)) = Open(Out, Key) else {
		return Err("test compile cache key is invalid".to_string());
	};

	Manager.Write(&Entry_Key, &Compiled)?;

	let _ = Manager.Collect_Keeping(&Entry_Key);

	Ok(())
}
