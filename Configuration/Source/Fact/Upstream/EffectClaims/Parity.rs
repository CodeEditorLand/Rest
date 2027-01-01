//! # Fact::Upstream::EffectClaims::Parity: Land wire/domain policy projection and parity snapshot harness
//!
//! ## Contract
//!
//! - `PolicyRow`: one reflected Land wire/domain claim with provenance:
//!   `Domain`, `Method`, `Kind`, `Known`, `Origin` (the authoritative class
//!   from `Classify::Fn`: protocol-method, api-declaration, land-policy,
//!   unknown), `Source` (`Mountain/Track/Effect/CreateEffectForRequest` for
//!   reflected domain claims, `Common::IPC::Channel` for the wire vocabulary)
//!   and the upstream `Version`/`Digest` carried by the fact snapshot.
//! - `Policy(Rows, Protocol, Api, Wires, Version, Digest) -> Vec<PolicyRow>`:
//!   the typed Land wire/domain policy projection over the rows Rest publishes
//!   through the existing `Store::Upstream::EffectClaim` family; no parallel
//!   table and no hand-maintained claim list.
//! - `Snapshot(Rows, Protocol, Api, Wires, Version, Digest, Expected) ->
//!   ParitySnapshot`: deterministic counts (Total, Exact, MainThread, origin
//!   classes), a stable row-set digest (`Hosted::Digest::Bytes` over sorted
//!   `Domain|Method|Kind|Known` lines) and the parity/classification findings
//!   (`Expected` is caller-supplied, so 425/421/46 never live in this owner).
//! - `Compare(Before, After) -> Vec<Finding>`: negative controls for the
//!   task-191 switch: reports `effect-claim-missing`, `effect-claim-extra` and
//!   `effect-claim-changed` (Kind/Known/Origin drift) between two snapshots, so
//!   the AST reflection and the upstream-fact classification must produce the
//!   same claim set before the scanner leaves are deleted.
//! - `MUST` stay pure over rows/facts already read; no file I/O, no hard-coded
//!   counts, no AST scanning.
//!
//! ## Limits
//!
//! - The snapshot is an in-memory/test-harness value (a recorded verification
//!   report is deferred until the verification phase is authorized).
//! - Land policy rows remain published through the existing
//!   `Store::Upstream::EffectClaim` rows by `Fact::Stage`; this module is the
//!   typed projection/provenance/parity layer, not a second store.

use bbtree::unsync::BBTreeSet;

use super::{
	Classify::{self, Expected, Finding, Report},
	Contract::Row,
};

/// One reflected Land wire/domain claim with typed provenance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyRow {
	pub Domain: String,

	pub Method: String,

	pub Kind: String,

	pub Known: bool,

	pub Origin: Classify::Origin,

	pub Source: String,

	pub Version: String,

	pub Digest: String,
}

/// Deterministic parity snapshot of one reflected claim table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParitySnapshot {
	pub Version: String,

	pub Digest: String,

	pub Row_Digest: String,

	pub Summary: Classify::Summary,

	pub Rows: Vec<PolicyRow>,

	pub Findings: Vec<Finding>,
}

fn Row_Line(Row: &Row::ContractRowRow) -> String {
	format!("{}|{}|{}|{}", Row.Domain, Row.Method, Row.Kind, Row.Known)
}

fn Sorted_Lines(Rows: &[Row::ContractRowRow]) -> Vec<String> {
	let mut Lines: Vec<String> = Rows.iter().map(Row_Line).collect();

	Lines.sort();

	Lines
}

/// Typed Land wire/domain policy projection with provenance.
pub fn Policy(
	Rows: &[Row::ContractRowRow],

	Protocol: &[Store::Upstream::VSCodeProtocolMethod::Type],

	Api: &[Store::Upstream::VSCodeAPI::Type],

	Wires: &BBTreeSet<String>,

	Version: &str,

	Digest: &str,
) -> Vec<PolicyRow> {
	let Report = Classify::Fn(Rows, Protocol, Api, Wires);

	Report
		.Rows
		.iter()
		.map(|Each| {
			PolicyRow {
				Domain: Each.Domain.clone(),

				Method: Each.Method.clone(),

				Kind: Each.Kind.clone(),

				Known: Each.Known,

				Origin: Each.Origin,

				Source: String::from(
					"Mountain/Track/Effect/CreateEffectForRequest",
				),

				Version: Version.to_string(),

				Digest: Digest.to_string(),
			}
		})
		.collect()
}

/// Observe one deterministic parity snapshot (counts, row digest,
/// classification findings).
pub fn Observe(
	Rows: &[Row::ContractRowRow],

	Protocol: &[Store::Upstream::VSCodeProtocolMethod::Type],

	Api: &[Store::Upstream::VSCodeAPI::Type],

	Wires: &BBTreeSet<String>,

	Version: &str,

	Digest: &str,
) -> ParitySnapshot {
	let Report: Report = Classify::Fn(Rows, Protocol, Api, Wires);

	Observe_Report(Rows, &Report, Protocol, Api, Wires, Version, Digest)
}

/// Build the deterministic snapshot fields from one classified report.
fn Observe_Report(
	Rows: &[Row::ContractRowRow],

	Report: &Report,

	Protocol: &[Store::Upstream::VSCodeProtocolMethod::Type],

	Api: &[Store::Upstream::VSCodeAPI::Type],

	Wires: &BBTreeSet<String>,

	Version: &str,

	Digest: &str,
) -> ParitySnapshot {
	let Lines = Sorted_Lines(Rows);

	let Joined = Lines.join("\n");

	ParitySnapshot {
		Version: Version.to_string(),

		Digest: Digest.to_string(),

		Row_Digest: Hosted::Digest::Bytes::Fn(Joined.as_bytes()),

		Summary: Report.Summary,

		Rows: Policy(Rows, Protocol, Api, Wires, Version, Digest),

		Findings: Classify::Findings(Report),
	}
}

/// Build one deterministic parity snapshot (counts, row digest, findings).
pub fn Snapshot(
	Rows: &[Row::ContractRowRow],

	Protocol: &[Store::Upstream::VSCodeProtocolMethod::Type],

	Api: &[Store::Upstream::VSCodeAPI::Type],

	Wires: &BBTreeSet<String>,

	Version: &str,

	Digest: &str,

	Expected: &Expected,
) -> ParitySnapshot {
	let Report: Report = Classify::Fn(Rows, Protocol, Api, Wires);

	let mut Snapshot =
		Observe_Report(Rows, &Report, Protocol, Api, Wires, Version, Digest);

	Snapshot.Findings.extend(Classify::Parity(&Report, Expected));

	Snapshot
}

/// Compare two snapshots: missing, extra and changed claim rows are findings.
pub fn Compare(
	Before: &ParitySnapshot,

	After: &ParitySnapshot,
) -> Vec<Finding> {
	let mut Out: Vec<Finding> = Vec::new();

	let Before_Map: bbtree::unsync::BBTreeMap<String, &PolicyRow> = Before
		.Rows
		.iter()
		.map(|Each| (format!("{}|{}", Each.Domain, Each.Method), Each))
		.collect();

	let After_Map: bbtree::unsync::BBTreeMap<String, &PolicyRow> = After
		.Rows
		.iter()
		.map(|Each| (format!("{}|{}", Each.Domain, Each.Method), Each))
		.collect();

	for (Key, Old) in &Before_Map {
		match After_Map.get(Key) {
			None => {
				Out.push(Finding {
					Code: "effect-claim-missing",

					Subject: Key.clone(),

					Detail: format!(
						"claim {Key} is present before the switch but absent after"
					),
				})
			},

			Some(New) => {
				if Old.Kind != New.Kind
					|| Old.Known != New.Known
					|| Old.Origin != New.Origin
				{
					Out.push(Finding {
						Code: "effect-claim-changed",

						Subject: Key.clone(),

						Detail: format!(
							"claim {Key} changed: kind {}->{} known {}->{} origin {}->{}",
							Old.Kind,
							New.Kind,
							Old.Known,
							New.Known,
							Old.Origin.Key(),
							New.Origin.Key()
						),
					});
				}
			},
		}
	}

	for Key in After_Map.keys() {
		if !Before_Map.contains_key(Key) {
			Out.push(Finding {
				Code: "effect-claim-extra",

				Subject: Key.clone(),

				Detail: format!(
					"claim {Key} is absent before the switch but present after"
				),
			});
		}
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::{Compare, Policy, Snapshot};
	use crate::Fact::Upstream::EffectClaims::{
		Classify::Expected,
		Contract::Row,
	};

	fn Claim(
		Domain: &str,

		Method: &str,

		Kind: &str,

		Known: bool,
	) -> Row::ContractRowRow {
		Row::ContractRowRow {
			Domain: Domain.to_string(),

			Method: Method.to_string(),

			Kind: Kind.to_string(),

			Known,
		}
	}

	#[test]
	fn snapshot_is_deterministic_and_compare_reports_missing_extra_changed() {
		let Rows = vec![
			Claim("Webview", "webview.customEditor.backup", "Exact", true),
			Claim("Webview", "webview.", "Prefix", false),
		];

		let Wires: bbtree::unsync::BBTreeSet<String> =
			bbtree::unsync::BBTreeSet::new();

		let Expected = Expected { Total: 2, Exact: 1, MainThread: 0 };

		let First =
			Snapshot(&Rows, &[], &[], &Wires, "1.152.0", "digest", &Expected);

		let Second =
			Snapshot(&Rows, &[], &[], &Wires, "1.152.0", "digest", &Expected);

		assert_eq!(First.Row_Digest, Second.Row_Digest);

		assert_eq!(First.Summary.Total, 2);

		assert_eq!(First.Summary.Exact, 1);

		assert!(First.Findings.is_empty());

		let PolicyRows = Policy(&Rows, &[], &[], &Wires, "1.152.0", "digest");

		assert_eq!(PolicyRows[0].Origin.Key(), "land-policy");

		let Mutated = vec![
			Claim("Webview", "webview.customEditor.backup", "Exact", false),
			Claim(
				"Webview",
				"webview.customEditor.revealSymbol",
				"Exact",
				true,
			),
		];

		let After = Snapshot(
			&Mutated,
			&[],
			&[],
			&Wires,
			"1.152.0",
			"digest",
			&Expected,
		);

		let Findings = Compare(&First, &After);

		let Codes: Vec<&str> = Findings.iter().map(|Each| Each.Code).collect();

		assert!(Codes.contains(&"effect-claim-changed"));

		assert!(Codes.contains(&"effect-claim-extra"));

		assert!(Codes.contains(&"effect-claim-missing"));
	}
}
