//! # Test::EffectClaims::PolicySnapshotPublishesAndCompares: the canonical policy rows produce a deterministic parity snapshot, publish and read provenance, and `Parity::Compare` reports missing, extra and changed members

/// The canonical policy rows produce a deterministic parity snapshot, publish
/// and read the typed provenance row, and `Parity::Compare` reports missing,
/// extra and changed members; parity counts are caller-supplied.
#[test]
pub fn Fn() {
	let Base = Scratch::Dir::Fn("effect-claims", "snapshot");

	let Domains = Base.join(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
	);

	let Probe = Domains.join("Probe");

	std::fs::create_dir_all(&Probe).expect("fixture dir");

	std::fs::write(
		Probe.join("Matches.rs"),
		r#"pub fn Fn(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Probe").contains(&MethodName)
}
"#,
	)
	.expect("fixture matches");

	std::fs::write(
		Probe.join("CreateEffect.rs"),
		r#"pub fn Fn(MethodName:&str, Parameters:Value) -> Option<u32> {
	match MethodName {
		"Probe.Read" | "Probe.Write" => Some(1),
		_ => None,
	}
}
"#,
	)
	.expect("fixture create effect");

	let Channel = Base.join("Channel.rs");

	std::fs::write(
		&Channel,
		"DefineChannels! {\n\tProbeRead => \"probe:read\",\n}\n",
	)
	.expect("fixture channel");

	let Rows =
		EffectClaims::Fn::Fn(&Domains, &Channel).expect("policy derives");

	let Wires: bbtree::unsync::BBTreeSet<String> =
		Contract::Wires::Fn(&Channel)
			.expect("wires read")
			.into_iter()
			.map(|Each| Contract::Normalise::Fn(&Each))
			.collect();

	let Before = Parity::Observe(&Rows, &[], &[], &Wires, "1.0.0", "digest");

	assert_eq!(Before.Version, "1.0.0");

	assert_eq!(Before.Digest, "digest");

	assert_eq!(Before.Summary.Total, 2);

	assert_eq!(Before.Summary.Exact, 2);

	assert_eq!(Before.Summary.MainThread, 0);

	assert!(!Before.Row_Digest.is_empty());

	assert_eq!(
		Before.Findings.len(),
		1,
		"Probe.Write is an unknown exact claim"
	);

	let Report = Classify::Fn(&Rows, &[], &[], &Wires);

	let Expected = Classify::Expected { Total: 2, Exact: 2, MainThread: 0 };

	assert!(Classify::Parity(&Report, &Expected).is_empty());

	let Wrong = Classify::Expected { Total: 2, Exact: 1, MainThread: 0 };

	assert_eq!(
		Classify::Parity(&Report, &Wrong).len(),
		1,
		"a mismatched caller-supplied parity target is a typed finding"
	);

	let Snapshot = EffectClaimPolicy::Snapshot::Observe(
		&Rows,
		&[],
		&[],
		&Wires,
		"1.0.0",
		"digest",
		"source-digest",
	);

	let Store_Path =
		Base.join(Common::Profile::Layout::Build::StoreFile::Const);

	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).expect("store dir");
	}

	EffectClaimPolicy::Snapshot::Record(&Store_Path, &Snapshot)
		.expect("record snapshot");

	let Read = Store::Upstream::EffectClaimSnapshot::Read_Current(&Store_Path)
		.expect("read snapshot");

	assert_eq!(
		Read.Key.as_str(),
		Store::Upstream::EffectClaimSnapshot::Active_Key
	);

	assert_eq!(Read.Version, "1.0.0");

	assert_eq!(Read.Digest, "digest");

	assert_eq!(Read.SourceDigest, "source-digest");

	assert_eq!(Read.RowDigest, Before.Row_Digest);

	assert_eq!(Read.Total, 2);

	assert_eq!(Read.Exact, 2);

	assert_eq!(Read.MainThread, 0);

	assert_eq!(Read.Unknown, 1);

	assert_eq!(Read.Findings.len(), 1);

	std::fs::write(
		Probe.join("CreateEffect.rs"),
		r#"pub fn Fn(MethodName:&str, Parameters:Value) -> Option<u32> {
	match MethodName {
		"Probe.Read" | "Probe.Call" => Some(1),
		_ => None,
	}
}
"#,
	)
	.expect("changed create effect");

	std::fs::write(
		&Channel,
		"DefineChannels! {\n\tProbeOther => \"probe:other\",\n}\n",
	)
	.expect("changed channel");

	let After_Rows =
		EffectClaims::Fn::Fn(&Domains, &Channel).expect("policy derives after");

	let After_Wires: bbtree::unsync::BBTreeSet<String> =
		Contract::Wires::Fn(&Channel)
			.expect("wires read after")
			.into_iter()
			.map(|Each| Contract::Normalise::Fn(&Each))
			.collect();

	let After =
		Parity::Observe(&After_Rows, &[], &[], &After_Wires, "1.0.0", "digest");

	let Codes: Vec<&str> =
		Parity::Compare(&Before, &After).iter().map(|Each| Each.Code).collect();

	assert!(
		Codes.contains(&"effect-claim-missing"),
		"Probe.Write is missing after the change: {Codes:?}"
	);

	assert!(
		Codes.contains(&"effect-claim-extra"),
		"Probe.Call is extra after the change: {Codes:?}"
	);

	assert!(
		Codes.contains(&"effect-claim-changed"),
		"Probe.Read Known/Origin drifted: {Codes:?}"
	);

	Scratch::Clean::Fn(&Base);
}

use LibraryRest::Fact::Upstream::{
	EffectClaimPolicy,
	EffectClaims::{self, Classify, Contract, Parity},
};
use TestSupport::Scratch;
