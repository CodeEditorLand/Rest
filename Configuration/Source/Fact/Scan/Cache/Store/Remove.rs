//! # Fact::Scan::Cache::Store::Remove: drop one cached record on its Relative shard
//!
//! ## Contract
//!
//! - `Fn(<Session>, <Relative>, <Key>) -> Result<bool, String>`: buffers a
//!   removal of one cache record in the shard selected by `Relative` on the
//!   held scan session; `Ok(true)` when a buffered or stored record was
//!   removed, `Ok(false)` when the key was absent or that shard is a read-only
//!   advisory fallback.
//! - `MUST` go through the same bounded pending batch as writes: the removal
//!   commits with the next batch or `Session::Flush`, and a session read sees
//!   the removal immediately.
//!
//! ## Limits
//!
//! - Advisory: a removed index record only costs one recomputation on the next
//!   scan; a failed commit is reported to the caller, which counts it.
//!
//! Because: the per-file index removes entries whose path left the walk and
//! must do so through the one held sharded writer handle rather than reopening
//! the database.

/// Remove one cache record through the held sharded scan session.
pub fn Fn(
	Session: &super::Session,

	Relative: &str,

	Key: &str,
) -> Result<bool, String> {
	Session.Remove(Relative, Key)
}
