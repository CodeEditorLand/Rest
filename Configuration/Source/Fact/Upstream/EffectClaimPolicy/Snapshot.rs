//! # Fact::Upstream::EffectClaimPolicy::Snapshot: publish the Land effect-claim parity/provenance row
//!
//! ## Contract
//!
//! - `Observe(Rows, Protocol, Api, Wires, Version, Digest, SourceDigest)`:
//!   classifies the policy rows against the Store upstream protocol/API facts
//!   and channel wires, builds the deterministic `Parity::Observe` snapshot and
//!   converts it into one typed `Store::Upstream::EffectClaimSnapshot` row.
//! - `Record(Store_Path, Snapshot)`: writes the typed snapshot row inside the
//!   Upstream shard publish transaction.
//! - `Record_Current(Store_Path, Land_Root)`: reads the committed
//!   `EffectClaim`, `VSCodeProtocolMethod`, `VSCodeAPI` and `FactSnapshot` rows
//!   and the channel wires, computes the snapshot with the upstream
//!   `Version`/`Digest` provenance from the fact snapshot plus the policy
//!   `SourceDigest`, records it and returns it.
//! - `MUST` stay pure over stored rows and the channel source; no claim name or
//!   count is hard-coded here.
//!
//! ## Limits
//!
//! - The row is a summary/provenance projection; the claim rows stay in
//!   `Store::Upstream::EffectClaim`.

/// Build one typed effect-claim snapshot row from the observed claims and
/// facts.
pub fn Observe(
	Rows: &[super::super::EffectClaims::Contract::Row::ContractRowRow],

	Protocol: &[Store::Upstream::VSCodeProtocolMethod::Type],

	Api: &[Store::Upstream::VSCodeAPI::Type],

	Wires: &BBTreeSet<String>,

	Version: &str,

	Digest: &str,

	Source_Digest: &str,
) -> Store::Upstream::EffectClaimSnapshot::Type {
	let Snapshot = super::super::EffectClaims::Parity::Observe(
		Rows, Protocol, Api, Wires, Version, Digest,
	);

	Store::Upstream::EffectClaimSnapshot::Type {
		Key: Store::Upstream::EffectClaimSnapshot::Active_Key.to_string(),

		Version: Snapshot.Version,

		Digest: Snapshot.Digest,

		SourceDigest: Source_Digest.to_string(),

		RowDigest: Snapshot.Row_Digest,

		Total: Snapshot.Summary.Total,

		Exact: Snapshot.Summary.Exact,

		MainThread: Snapshot.Summary.MainThread,

		ProtocolMethod: Snapshot.Summary.ProtocolMethod,

		ApiDeclaration: Snapshot.Summary.ApiDeclaration,

		LandPolicy: Snapshot.Summary.LandPolicy,

		Unknown: Snapshot.Summary.Unknown,

		Findings: Snapshot
			.Findings
			.iter()
			.map(|Each| {
				Store::Upstream::EffectClaimSnapshot::EffectClaimSnapshotFinding {
					Code:Each.Code.to_string(),

					Subject:Each.Subject.clone(),

					Detail:Each.Detail.clone(),
				}
			})
			.collect(),
	}
}

/// Publish one effect-claim snapshot row into the Upstream shard.
///
/// # Errors
///
/// Returns a message when the snapshot row cannot be written.
pub fn Record(
	Store_Path: &Path,

	Snapshot: &Store::Upstream::EffectClaimSnapshot::Type,
) -> Result<usize, String> {
	Store::Shard::Publish::Fn(
		Store_Path,
		Store::Shard::Enum::StoreShardEnum::Upstream,
		|| {
			Store::Upstream::EffectClaimSnapshot::Write(
				Store_Path,
				std::slice::from_ref(Snapshot),
			)
		},
	)?;

	Ok(1)
}

/// Read the committed facts, compute and record the current effect-claim
/// snapshot.
///
/// # Errors
///
/// Returns a message when a stored row, the fact snapshot, the channel source
/// or the snapshot write cannot be read or written.
pub fn Record_Current(
	Store_Path: &Path,

	Land_Root: &Path,
) -> Result<Store::Upstream::EffectClaimSnapshot::Type, String> {
	let Rows: Vec<Row::ContractRowRow> =
		Store::Upstream::EffectClaim::Read(Store_Path)
			.map_err(|Why| {
				format!("effect claim snapshot: EffectClaim rows: {Why}")
			})?
			.into_iter()
			.map(|Each| {
				Row::ContractRowRow {
					Domain: Each.Domain,

					Method: Each.Method,

					Kind: Each.Kind,

					Known: Each.Known,
				}
			})
			.collect();

	let Protocol = Store::Upstream::VSCodeProtocolMethod::Read(Store_Path)
		.map_err(|Why| {
			format!("effect claim snapshot: VSCodeProtocolMethod rows: {Why}")
		})?;

	let Api = Store::Upstream::VSCodeAPI::Read(Store_Path).map_err(|Why| {
		format!("effect claim snapshot: VSCodeAPI rows: {Why}")
	})?;

	let Manifest = Store::Upstream::FactSnapshot::Read_Manifest(Store_Path)
		.map_err(|Why| format!("effect claim snapshot: FactSnapshot: {Why}"))?;

	let Channel = Land_Root.join(super::Derive::Channel_Relative);

	let Wires: BBTreeSet<String> = Wires::Fn(&Channel)?
		.into_iter()
		.map(|Each| Normalise::Fn(&Each))
		.collect();

	let Source_Digest = super::Derive::Input_Digest(Land_Root);

	let Snapshot = Observe(
		&Rows,
		&Protocol,
		&Api,
		&Wires,
		&Manifest.Upstream.Version,
		&Manifest.Upstream.Digest,
		&Source_Digest,
	);

	Record(Store_Path, &Snapshot)?;

	Ok(Snapshot)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use super::super::EffectClaims::Contract::{Normalise, Row, Wires};
