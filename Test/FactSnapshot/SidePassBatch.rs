//! # Test::FactSnapshot::SidePassBatch: one batched Rest Fact side-pass transaction
//!
//! ## Contract
//!
//! - `Batched_Publish_Equals_Sequential_And_Is_Idempotent`: `SidePass::Publish`
//!   runs every pass in one `Store::Shard::Publish::Group` transaction; nested
//!   shard publishes join it and defer their seals, so touched shards are
//!   sealed once. Rows, all shard digests and `Shard::Verify` equal the
//!   sequential per-pass writes plus `Seal::All`, and a second identical batch
//!   writes zero rows with unchanged digests.
//! - `Batched_Publish_Rolls_Back_All_Passes_On_Failure`: a failing pass still
//!   lets later passes run and reports every result, but the transaction rolls
//!   back all batched rows and shard manifests to the prior state; a fresh
//!   store keeps no rows or manifests after a failed batch.
//! - `MUST` use temporary directories only; no repository store is touched.

use LibraryRest::CLI::Run::Inspect::Fact::SidePass;

use Store::Shard::Enum::StoreShardEnum as Shard;

fn Constant(Name: &str) -> Store::Upstream::Constant::Type {

	Store::Upstream::Constant::Type {
		Name: Name.to_string(),

		Value: String::from("value"),

		Family: String::from("family"),

		Origin: String::from("origin:1"),
	}
}

fn Extension_Point(ID: &str) -> Store::Interface::ExtensionPoint::Type {

	Store::Interface::ExtensionPoint::Type {
		ID: ID.to_string(),

		Owner: String::from("owner"),

		Module: String::from("module"),

		Line: Some(1),
	}
}

fn Require(Name: &str) -> Store::Runtime::Require::Type {

	Store::Runtime::Require::Type {
		Kind: String::from("Binary"),

		Name: Name.to_string(),

		Version: String::from("1"),

		Why: String::from("why"),

		Probe: vec![String::from("probe")],

		Installers: Vec::new(),
	}
}

#[test]
fn Batched_Publish_Equals_Sequential_And_Is_Idempotent() {

	let Dir = TestSupport::Scratch::Dir::Fn("rest-sidepass", "batch");

	let Batched = Dir.join("Batched.redb");

	let Sequential = Dir.join("Sequential.redb");

	let Shards = [Shard::Upstream, Shard::Interface, Shard::Runtime];

	let mut Passes = vec![
		SidePass::Pass::New("upstream", || {
			Store::Shard::Publish::Fn(&Batched, Shard::Upstream, || {
				Store::Upstream::Constant::Write(
					&Batched,

					&[Constant("A"), Constant("B")],
				)
			})
		}),

		SidePass::Pass::New("interface", || {
			Store::Shard::Publish::Fn(&Batched, Shard::Interface, || {
				Store::Interface::ExtensionPoint::Write(
					&Batched,

					&[Extension_Point("ep.a")],
				)
			})
		}),

		SidePass::Pass::New("runtime", || {
			Store::Runtime::Require::Write(&Batched, &[Require("git")])
		}),
	];

	let Outcome = SidePass::Publish(&Batched, &Shards, &mut Passes);

	assert!(Outcome.Committed, "the batch commits: {:?}", Outcome.Error);

	assert_eq!(Outcome.Results.len(), 3);

	assert_eq!(Outcome.Results[0].0, "upstream");

	assert_eq!(Outcome.Results[0].1, Ok(2));

	assert_eq!(Outcome.Results[1].0, "interface");

	assert_eq!(Outcome.Results[1].1, Ok(1));

	assert_eq!(Outcome.Results[2].0, "runtime");

	assert_eq!(Outcome.Results[2].1, Ok(1));

	// The group sealed every touched shard once; untouched shards stay
	// unsealed.
	for Each in Shards {
		assert!(
			Store::Shard::Manifest::Read::Fn(&Batched, Each)
				.expect("read shard manifest")
				.is_some(),

			"touched shard {Each:?} is sealed in the batch commit"
		);
	}

	assert!(
		Store::Shard::Manifest::Read::Fn(&Batched, Shard::Lifecycle)
			.expect("read untouched manifest")
			.is_none()
	);

	// Sequential control: the same writes in separate transactions plus
	// Seal::All.
	Store::Upstream::Constant::Write(
		&Sequential,

		&[Constant("A"), Constant("B")],
	)
	.expect("sequential constants");

	Store::Interface::ExtensionPoint::Write(
		&Sequential,

		&[Extension_Point("ep.a")],
	)
	.expect("sequential extension point");

	Store::Runtime::Require::Write(&Sequential, &[Require("git")])
		.expect("sequential require");

	Store::Shard::Seal::All::Fn(&Sequential).expect("sequential seal");

	Store::Shard::Seal::All::Fn(&Batched).expect("seal untouched batch shards");

	for Each in Store::Shard::All::Fn() {
		assert_eq!(
			Store::Shard::Digest::Fn(&Batched, Each).expect("batch digest"),

			Store::Shard::Digest::Fn(&Sequential, Each)
				.expect("sequential digest"),

			"shard {Each:?} digest equals the sequential publish"
		);
	}

	assert!(
		Store::Shard::Verify::Fn(&Batched).expect("verify batch").is_empty(),

		"the batched store verifies clean"
	);

	assert!(
		Store::Shard::Verify::Fn(&Sequential)
			.expect("verify sequential")
			.is_empty(),

		"the sequential store verifies clean"
	);

	assert_eq!(
		Store::Upstream::Constant::Read(&Batched)
			.expect("read batch constants"),

		Store::Upstream::Constant::Read(&Sequential)
			.expect("read sequential constants")
	);

	assert_eq!(
		Store::Interface::ExtensionPoint::Read(&Batched)
			.expect("read batch extension points"),

		Store::Interface::ExtensionPoint::Read(&Sequential)
			.expect("read sequential extension points")
	);

	assert_eq!(
		Store::Runtime::Require::Read(&Batched).expect("read batch require"),

		Store::Runtime::Require::Read(&Sequential)
			.expect("read sequential require")
	);

	let Before: Vec<String> = Store::Shard::All::Fn()
		.into_iter()
		.map(|Shard| Store::Shard::Digest::Fn(&Batched, Shard).expect("digest"))
		.collect();

	// Idempotent second batch: every pass reports zero changed rows, no shard
	// digest changes and the store still verifies clean.
	let mut Repeat = vec![
		SidePass::Pass::New("upstream", || {
			Store::Shard::Publish::Fn(&Batched, Shard::Upstream, || {
				Store::Upstream::Constant::Write(
					&Batched,

					&[Constant("A"), Constant("B")],
				)
			})
		}),

		SidePass::Pass::New("interface", || {
			Store::Shard::Publish::Fn(&Batched, Shard::Interface, || {
				Store::Interface::ExtensionPoint::Write(
					&Batched,

					&[Extension_Point("ep.a")],
				)
			})
		}),

		SidePass::Pass::New("runtime", || {
			Store::Runtime::Require::Write(&Batched, &[Require("git")])
		}),
	];

	let Repeated = SidePass::Publish(&Batched, &Shards, &mut Repeat);

	assert!(Repeated.Committed, "the repeated batch commits");

	for (_, Result) in &Repeated.Results {
		assert_eq!(
			Result,

			&Ok::<usize, String>(0),

			"an identical pass writes no row"
		);
	}

	let After: Vec<String> = Store::Shard::All::Fn()
		.into_iter()
		.map(|Shard| Store::Shard::Digest::Fn(&Batched, Shard).expect("digest"))
		.collect();

	assert_eq!(After, Before, "an identical batch keeps every shard digest");

	assert!(
		Store::Shard::Verify::Fn(&Batched).expect("verify repeated").is_empty()
	);

	let _ = std::fs::remove_dir_all(&Dir);
}

#[test]
fn Batched_Publish_Rolls_Back_All_Passes_On_Failure() {

	let Dir = TestSupport::Scratch::Dir::Fn("rest-sidepass", "rollback");

	let Store = Dir.join("Rollback.redb");

	let Shards = [Shard::Upstream, Shard::Interface, Shard::Runtime];

	// Establish a committed baseline through one successful batch.
	let mut Seed = vec![
		SidePass::Pass::New("upstream", || {
			Store::Shard::Publish::Fn(&Store, Shard::Upstream, || {
				Store::Upstream::Constant::Write(&Store, &[Constant("A")])
			})
		}),

		SidePass::Pass::New("interface", || {
			Store::Interface::ExtensionPoint::Write(
				&Store,

				&[Extension_Point("ep.a")],
			)
		}),

		SidePass::Pass::New("runtime", || {
			Store::Runtime::Require::Write(&Store, &[Require("git")])
		}),
	];

	assert!(SidePass::Publish(&Store, &Shards, &mut Seed).Committed);

	Store::Shard::Seal::All::Fn(&Store).expect("seal baseline");

	let Baseline: Vec<String> = Store::Shard::All::Fn()
		.into_iter()
		.map(|Shard| {
			Store::Shard::Digest::Fn(&Store, Shard).expect("baseline digest")
		})
		.collect();

	let Constants_Before =
		Store::Upstream::Constant::Read(&Store).expect("read constants");

	let Points_Before =
		Store::Interface::ExtensionPoint::Read(&Store).expect("read points");

	let Requires_Before =
		Store::Runtime::Require::Read(&Store).expect("read requires");

	// A later pass fails after earlier passes wrote: every pass still runs and
	// reports, and the whole batch rolls back to the committed baseline.
	let mut Failing = vec![
		SidePass::Pass::New("upstream", || {
			Store::Shard::Publish::Fn(&Store, Shard::Upstream, || {
				Store::Upstream::Constant::Write(&Store, &[Constant("C")])
			})
		}),

		SidePass::Pass::New("interface", || {
			Store::Interface::ExtensionPoint::Write(
				&Store,

				&[Extension_Point("ep.b")],
			)?;

			Err(String::from("boom"))
		}),

		SidePass::Pass::New("runtime", || {
			Store::Runtime::Require::Write(&Store, &[Require("git2")])
		}),
	];

	let Outcome = SidePass::Publish(&Store, &Shards, &mut Failing);

	assert!(!Outcome.Committed, "a failing pass refuses the batch");

	assert_eq!(Outcome.Results.len(), 3, "every pass still runs and reports");

	assert!(Outcome.Results[0].1.is_ok(), "the earlier pass ran");

	assert_eq!(Outcome.Results[1].1, Err(String::from("boom")));

	assert!(Outcome.Results[2].1.is_ok(), "the later pass ran");

	assert!(
		Outcome
			.Error
			.as_deref()
			.is_some_and(|Why| Why.contains("interface: boom")),

		"the group error names the failed pass"
	);

	assert_eq!(
		Store::Upstream::Constant::Read(&Store)
			.expect("read constants after rollback"),

		Constants_Before,

		"the upstream pass rolled back"
	);

	assert_eq!(
		Store::Interface::ExtensionPoint::Read(&Store)
			.expect("read points after rollback"),

		Points_Before,

		"the failing interface pass rolled back"
	);

	assert_eq!(
		Store::Runtime::Require::Read(&Store)
			.expect("read requires after rollback"),

		Requires_Before,

		"the later runtime pass rolled back"
	);

	let After: Vec<String> = Store::Shard::All::Fn()
		.into_iter()
		.map(|Shard| {
			Store::Shard::Digest::Fn(&Store, Shard).expect("after digest")
		})
		.collect();

	assert_eq!(After, Baseline, "every shard digest matches the baseline");

	assert!(
		Store::Shard::Verify::Fn(&Store).expect("verify baseline").is_empty(),

		"the rolled-back store still verifies clean"
	);

	// A failed batch on a fresh store leaves no rows and no shard manifests.
	let Fresh = Dir.join("Fresh.redb");

	let mut Fresh_Failing = vec![
		SidePass::Pass::New("upstream", || {
			Store::Upstream::Constant::Write(&Fresh, &[Constant("A")])
		}),

		SidePass::Pass::New("interface", || {
			Store::Interface::ExtensionPoint::Write(
				&Fresh,

				&[Extension_Point("ep.a")],
			)?;

			Err(String::from("fresh boom"))
		}),
	];

	let Failed = SidePass::Publish(
		&Fresh,

		&[Shard::Upstream, Shard::Interface],

		&mut Fresh_Failing,
	);

	assert!(!Failed.Committed);

	assert_eq!(
		Store::Upstream::Constant::Read(&Fresh).expect("read fresh constants"),

		Vec::new()
	);

	assert_eq!(
		Store::Interface::ExtensionPoint::Read(&Fresh)
			.expect("read fresh points"),

		Vec::new()
	);

	for Each in [Shard::Upstream, Shard::Interface] {
		assert!(
			Store::Shard::Manifest::Read::Fn(&Fresh, Each)
				.expect("read fresh manifest")
				.is_none(),

			"a failed fresh batch leaves no manifest for {Each:?}"
		);
	}

	let _ = std::fs::remove_dir_all(&Dir);
}
