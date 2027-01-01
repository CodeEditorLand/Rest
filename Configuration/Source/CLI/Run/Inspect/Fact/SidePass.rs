//! # CLI::Run::Inspect::Fact::SidePass: one batched side-pass publish transaction
//!
//! ## Contract
//!
//! - `Pass::New(<Name>, <Run>)`: one named side-pass write closure returning
//!   the number of rows written.
//! - `Publish(<Store>, <Shards>, <Passes>) -> Outcome`: runs every pass
//!   sequentially inside one `Store::Shard::Publish::Group::Fn` transaction
//!   covering `Shards`; nested `Store::Shard::Publish::Fn` calls join that
//!   transaction and defer their shard seals to the group, so every touched
//!   shard is sealed once in the same commit and each family writer keeps the
//!   shared `Row_Diff`/digest planning and exact metadata/provenance.
//! - `MUST` run every pass even after another fails so all failures are
//!   reported; any failed pass or seal drops the transaction, so no batched row
//!   or shard manifest changes (all-or-nothing side-pass publish).
//! - `Outcome.Results`: each pass's name and result in call order; `Committed`
//!   is true only when every pass succeeded and the transaction committed;
//!   `Error` carries the joined pass failures or the group/seal error.
//!
//! ## Limits
//!
//! - Passes must use Family/shard writers that join the active
//!   `Foundation::Family::Txn`; direct redb or `Derived::Publish` transactions
//!   must run after this batch commits.
//! - Deferred shard seals are per-thread; the passes run on the calling thread.

/// One named side-pass write closure.
pub struct Pass<'a> {

	/// Diagnostic pass name (`routeShell`, `lifecyclePhase`, ...).
	pub Name:&'static str,

	/// The write closure returning the written row count.
	pub Run:Box<dyn FnMut() -> Result<usize, String> + 'a>,
}

impl<'a> Pass<'a> {

	/// Build one named pass.
	pub fn New(
		Name:&'static str,

		Run:impl FnMut() -> Result<usize, String> + 'a,
	) -> Self {
		Pass { Name, Run:Box::new(Run) }
	}
}

/// Result of one batched side-pass publish.
pub struct Outcome {

	/// Each pass's name and result in call order.
	pub Results:Vec<(&'static str, Result<usize, String>)>,

	/// Whether every pass succeeded and the group transaction committed.
	pub Committed:bool,

	/// The joined pass failure or group/seal error when not committed.
	pub Error:Option<String>,
}

/// Run all side-pass writes in one shard-group transaction.
pub fn Publish(
	Store:&std::path::Path,

	Shards:&[Store::Shard::Enum::StoreShardEnum],

	Passes:&mut [Pass<'_>],
) -> Outcome {

	let mut Results:Vec<(&'static str, Result<usize, String>)> =
		Vec::with_capacity(Passes.len());

	let Batch = Store::Shard::Publish::Group::Fn(Store, Shards, || {
		for Each in Passes.iter_mut() {
			let Result = (Each.Run)();

			Results.push((Each.Name, Result));
		}

		let Failed:Vec<String> = Results
			.iter()
			.filter_map(|(Name, Result)| {
				Result
					.as_ref()
					.err()
					.map(|Why| format!("{Name}: {Why}"))
			})
			.collect();

		if Failed.is_empty() {
			Ok(())
		} else {
			Err(Failed.join("; "))
		}
	});

	let Error = Batch.err();

	Outcome { Results, Committed:Error.is_none(), Error }
}

use std::path::Path;
