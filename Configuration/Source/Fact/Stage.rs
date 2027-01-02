//! # Fact::Stage: the all-or-nothing staged write of one fact generation
//!
//! ## Contract
//!
//! - `Begin(<Final>, <Store>) -> Result<Stage, String>`: takes the fact
//!   generation lock (`<Final>/.fact.lock`) through the shared
//!   `Hosted::FactScan::Lock::Exclusive::Fn` owner and creates a unique staging
//!   directory beside the final tree (`<Final>/.staging-<pid>-<nanos>`). A
//!   second generation waits for the lock (bounded wait); a lock whose recorded
//!   PID is no longer alive is taken over immediately, and a lock older than
//!   one hour is the fallback for unparseable/foreign locks. After taking the
//!   lock it removes abandoned `.staging-<pid>-<nanos>` directories whose
//!   recorded PID is not alive, leaving live owners and foreign names
//!   untouched.
//! - `Dir()`: the staging directory every writer receives instead of the final
//!   directory.
//! - `Commit(<Scanned>, <Skipped>)`: builds the snapshot from the staged files
//!   (`Fact::Manifest::Commit_From`), copies any staged table whose bytes
//!   differ into the final directory through `Hosted::File::Writes::CopyChanged::Text`
//!   (bounded streaming compare and atomic copy that still refuses a non-UTF-8
//!   staged table; the fact pass stages no JSON table, so this is normally
//!   empty), and publishes the snapshot as the typed
//!   `Store::Upstream::FactSnapshot` metadata row LAST as the commit marker. On
//!   any error the snapshot row is not written; the next freshness check
//!   reports the missing snapshot and regenerates.
//! - `Drop`: removes the staging directory and releases the lock when the stage
//!   was not committed; a failed generation therefore leaves the final fact
//!   tree untouched.
//! - `MUST` never write into the final tree before every staged pass succeeded:
//!   `Fact::Fn` only calls `Commit` when no required pass failed.
//!
//! ## Limits
//!
//! - Each table replacement is atomic (rename); the set of tables is
//!   all-or-nothing by the manifest-last protocol, not one filesystem
//!   transaction. A crash between table renames leaves the old manifest, which
//!   the freshness gate reports as `table-digest` and regenerates.
//! - The lock is advisory between processes that both use `Fact::Stage`; it is
//!   not a filesystem lock shared with arbitrary readers.
//! - It does not fsync; see `Hosted::File::Writes::WriteAtomic`.
//! - Liveness is delegated to
//!   `Hosted::Platform::Process::Native::Is_Alive::Fn`: a staging directory
//!   whose PID has been reused by a newer process is left alone, and an
//!   unparseable staging name is never removed.

use std::{
	path::{Path, PathBuf},
	time::Duration,
};

/// Lock wait before refusing: a full scan can take several minutes.
const Lock_Wait: Duration = Duration::from_secs(1800);

/// Age after which a lock file is considered abandoned.
const Lock_Stale: Duration = Duration::from_secs(3600);

/// One in-progress staged fact generation.
pub struct Stage {
	Final: PathBuf,

	Staging: PathBuf,

	_Lock: Hosted::FactScan::Lock::Exclusive::Guard,

	Store_Path: PathBuf,

	Done: bool,
}

/// Take the fact generation lock and create the staging directory.
///
/// # Errors
///
/// Returns a message when the lock cannot be taken before the wait deadline or
/// the staging directory cannot be created.
pub fn Begin(Final: &Path, Store_Path: &Path) -> Result<Stage, String> {
	std::fs::create_dir_all(Final)
		.map_err(|Why| format!("fact dir {}: {Why}", Final.display()))?;

	let Lock = Final.join(".fact.lock");

	let Guard = Hosted::FactScan::Lock::Exclusive::Fn(
		&Lock,
		Lock_Wait,
		Lock_Stale,
		None,
		&Hosted::Time::System_Clock::System_Clock::New(),
	)?;

	Clean_Stale_Staging(Final);

	let Nanos = Hosted::Time::Now_Nanos::Fn();

	let Staging =
		Final.join(format!(".staging-{}-{Nanos}", std::process::id()));

	if let Err(Why) = std::fs::create_dir_all(&Staging) {
		return Err(format!("fact staging {}: {Why}", Staging.display()));
	}

	Ok(Stage {
		Final: Final.to_path_buf(),

		Staging,

		_Lock: Guard,

		Store_Path: Store_Path.to_path_buf(),

		Done: false,
	})
}

/// Removes abandoned `.staging-<pid>-<nanos>` directories whose recorded PID
/// is no longer alive. Live owners and unparseable/foreign names stay.
fn Clean_Stale_Staging(Final: &Path) {
	let Ok(Entries) = std::fs::read_dir(Final) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Name = Entry.file_name();

		let Some(Name) = Name.to_str() else {
			continue;
		};

		let Some(Rest) = Name.strip_prefix(".staging-") else {
			continue;
		};

		let Some((PID_Text, _)) = Rest.split_once('-') else {
			continue;
		};

		let Ok(PID) = PID_Text.parse::<u32>() else {
			continue;
		};

		if PID == 0 || PID == std::process::id() {
			continue;
		}

		let Is_Directory =
			Entry.file_type().map(|Each| Each.is_dir()).unwrap_or(false);

		if Is_Directory && !Hosted::Platform::Process::Native::Is_Alive::Fn(PID)
		{
			let _ = std::fs::remove_dir_all(Entry.path());
		}
	}
}

impl Stage {
	/// The staging directory every fact writer receives.
	pub fn Dir(&self) -> &Path { &self.Staging }

	/// Commit every staged table and the manifest into the final directory.
	///
	/// # Errors
	///
	/// Returns a message when the manifest cannot be built, a table cannot be
	/// read or written, or the manifest cannot be written. The manifest is only
	/// written after every table succeeded.
	pub fn Commit(
		mut self,

		Scanned: usize,

		Skipped: usize,
	) -> Result<(), String> {
		let Land_Root = super::Manifest::Land_Root();

		let Snapshot = super::Manifest::Commit_From(
			&self.Staging,
			&Land_Root,
			Scanned,
			Skipped,
		)?;

		let Entries = std::fs::read_dir(&self.Staging).map_err(|Why| {
			format!("fact staging {}: {Why}", self.Staging.display())
		})?;

		let mut Names: Vec<String> = Entries
			.filter_map(|Each| Each.ok())
			.map(|Each| Each.file_name().to_string_lossy().into_owned())
			.filter(|Name| Name.ends_with(".json"))
			.collect();

		Names.sort();

		for Name in &Names {
			let Path = self.Staging.join(Name);

			let Target = self.Final.join(Name);

			match Hosted::File::Writes::CopyChanged::Text(&Path, &Target) {
				Ok(_) => {},

				Err(Hosted::File::Writes::CopyChanged::Fault::Read { Why, .. }) => {
					return Err(format!(
						"fact staging read {}: {Why}",
						Path.display()
					));
				},

				Err(Hosted::File::Writes::CopyChanged::Fault::Not_Utf8 {
					Why, ..
				}) => {
					return Err(format!(
						"fact table {Name} is not UTF-8: {Why}"
					));
				},

				Err(Hosted::File::Writes::CopyChanged::Fault::Write {
					Why, ..
				}) => {
					return Err(Why);
				},
			}
		}

		// The commit marker: the typed snapshot row is written only after every
		// staged table is in place. No `manifest.json` file is written.
		Store::Upstream::FactSnapshot::Write_Manifest(
			&self.Store_Path,
			&Snapshot,
		)
		.map_err(|Why| format!("fact snapshot row: {Why}"))?;

		self.Done = true;

		Ok(())
	}
}

impl Drop for Stage {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Staging); }
}
