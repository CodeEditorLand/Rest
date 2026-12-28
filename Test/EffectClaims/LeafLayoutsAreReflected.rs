/// Leaf `<Domain>/Matches.rs` + `<Domain>/CreateEffect.rs` domains are
/// reflected by directory name, legacy flat `<Domain>.rs` domains still work,
/// and thin routers, helper directories and nested MainThread subdomains add
/// no rows.
#[test]
pub fn Fn() {

	let Base = std::env::temp_dir()
		.join(format!("effect-claims-leaf-{}", std::process::id()));

	let Domains =
		Base.join("Configuration/Source/Track/Effect/CreateEffectForRequest");

	std::fs::create_dir_all(&Domains).expect("fixture domains");

	let Generated = Base.join("Configuration/Generated/Rest/EffectClaims.rs");

	std::fs::create_dir_all(Generated.parent().expect("generated parent"))
		.expect("fixture generated dir");

	std::fs::write(
		&Generated,

		r#"pub const Rows:&[(&str, &str, &str)] = &[
	("LeafGenerated", "LeafGenerated.Read", "Exact"),
	("LeafGenerated", "LeafGenerated.Retired", "Exact"),
	("LeafGenerated", "leaf:", "Prefix"),
	("LeafGenerated", "~leaf", "Suffix"),
	("LeafGenerated", "LeafGenerated.Gate", "Gate"),
	("LeafRetired", "LeafRetired.Keep", "Exact"),
	("LeafRetired", "LeafRetired.Retired", "Exact"),
	("LeafRetired", "leafretired:", "Prefix"),
];
"#,
	)
	.expect("fixture generated rows");

	let Channel = Base.join("Channel.rs");

	std::fs::write(
		&Channel,

		r#"DefineChannels! {
	LeafRead => "leaf:read",
	LeafWrite => "leaf:write",
	LeafArmsRead => "leafarms:read",
	LeafGeneratedRead => "leafgenerated:read",
	LeafRetiredKeep => "leafretired:keep",
	LegacyRead => "legacy:read",
	MainThreadRead => "mainthread:read",
}
"#,
	)
	.expect("fixture channel");

	// A leaf directory with a thin router beside it: the directory owns the
	// domain and the router contributes no duplicate rows.
	std::fs::write(
		Domains.join("Leaf.rs"),

		r#"pub mod Matches;

pub mod CreateEffect;
"#,
	)
	.expect("fixture leaf router");

	let Leaf = Domains.join("Leaf");

	std::fs::create_dir_all(&Leaf).expect("fixture leaf dir");

	std::fs::write(
		Leaf.join("Matches.rs"),

		r#"pub fn Fn(MethodName:&str) -> bool {
	match MethodName {
		"Leaf.Read" | "Leaf.Write" => true,
		_ => false,
	}
}
"#,
	)
	.expect("fixture leaf matches");

	std::fs::write(
		Leaf.join("CreateEffect.rs"),

		r#"pub fn Fn<R:Runtime>(MethodName:&str, Parameters:Value) -> Option<u32> {
	match MethodName {
		"Leaf.Read" => Some(1),
		"Leaf.Ignored" => Some(2),
		_ => None,
	}
}
"#,
	)
	.expect("fixture leaf create effect");

	// A leaf directory whose predicate delegates to generated `Claims` and
	// whose `CreateEffect.rs` supplies the arms when the generated table has
	// no rows for the domain.
	let LeafArms = Domains.join("LeafArms");

	std::fs::create_dir_all(&LeafArms).expect("fixture leaf arms dir");

	std::fs::write(
		LeafArms.join("Matches.rs"),

		r#"pub fn Fn(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("LeafArms").contains(&MethodName)
}
"#,
	)
	.expect("fixture leaf arms matches");

	std::fs::write(
		LeafArms.join("CreateEffect.rs"),

		r#"pub fn Fn<R:Runtime>(MethodName:&str, Parameters:Value) -> Option<u32> {
	match MethodName {
		"LeafArms.Read" | "LeafArms.Write" => Some(1),
		_ => None,
	}
}
"#,
	)
	.expect("fixture leaf arms create effect");

	// A leaf directory whose predicate delegates to generated `Matches`: the
	// generated table owns its kinds, its current `CreateEffect.rs` arms keep
	// the exact rows they still implement and prune retired exact rows.
	let LeafGenerated = Domains.join("LeafGenerated");

	std::fs::create_dir_all(&LeafGenerated)
		.expect("fixture leaf generated dir");

	std::fs::write(
		LeafGenerated.join("Matches.rs"),

		r#"pub fn Fn(MethodName:&str) -> bool {
	crate::EffectClaims::Matches("LeafGenerated", MethodName)
}
"#,
	)
	.expect("fixture leaf generated matches");

	std::fs::write(
		LeafGenerated.join("CreateEffect.rs"),

		r#"pub fn Fn<R:Runtime>(MethodName:&str, Parameters:Value) -> Option<u32> {
	match MethodName {
		"LeafGenerated.Read" => Some(1),
		"LeafGenerated.Fallback" => Some(2),
		_ => None,
	}
}
"#,
	)
	.expect("fixture leaf generated create effect");

	// A leaf directory whose predicate delegates to generated `Claims` and
	// whose `CreateEffect.rs` no longer handles a generated exact row: the
	// retired exact row is pruned while the backed exact row and the pattern
	// rows stay.
	let LeafRetired = Domains.join("LeafRetired");

	std::fs::create_dir_all(&LeafRetired).expect("fixture leaf retired dir");

	std::fs::write(
		LeafRetired.join("Matches.rs"),

		r#"pub fn Fn(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("LeafRetired").contains(&MethodName)
}
"#,
	)
	.expect("fixture leaf retired matches");

	std::fs::write(
		LeafRetired.join("CreateEffect.rs"),

		r#"pub fn Fn<R:Runtime>(MethodName:&str, Parameters:Value) -> Option<u32> {
	match MethodName {
		"LeafRetired.Keep" => Some(1),
		_ => None,
	}
}
"#,
	)
	.expect("fixture leaf retired create effect");

	// A leaf directory without `CreateEffect.rs`: its `Matches.rs` predicate
	// is still reflected.
	let NoCreate = Domains.join("NoCreate");

	std::fs::create_dir_all(&NoCreate).expect("fixture no-create dir");

	std::fs::write(
		NoCreate.join("Matches.rs"),

		r#"pub fn Fn(MethodName:&str) -> bool {
	match MethodName {
		"NoCreate.Read" => true,
		_ => false,
	}
}
"#,
	)
	.expect("fixture no-create matches");

	// A leaf `Matches.rs` with only the legacy `Matches` name has no `Fn`
	// predicate and is skipped.
	let OldName = Domains.join("OldName");

	std::fs::create_dir_all(&OldName).expect("fixture old-name dir");

	std::fs::write(
		OldName.join("Matches.rs"),

		r#"pub fn Matches(MethodName:&str) -> bool {
	match MethodName {
		"OldName.Read" => true,
		_ => false,
	}
}
"#,
	)
	.expect("fixture old-name matches");

	// A legacy flat domain keeps its old `Matches`/`CreateEffect` names.
	std::fs::write(
		Domains.join("Legacy.rs"),

		r#"pub fn Matches(MethodName:&str) -> bool {
	match MethodName {
		"Legacy.Read" => true,
		_ => false,
	}
}

pub fn CreateEffect<R:Runtime>(MethodName:&str, Parameters:Value) -> Option<u32> {
	match MethodName {
		"Legacy.Read" => Some(1),
		_ => None,
	}
}
"#,
	)
	.expect("fixture legacy domain");

	// A thin flat router without `Matches` is skipped.
	std::fs::write(
		Domains.join("RouterOnly.rs"),

		r#"pub mod Matches;

pub mod CreateEffect;
"#,
	)
	.expect("fixture router-only");

	// MainThread's top-level leaf directory is a domain, but its nested
	// subdomain directories are not recursed into.
	let MainThread = Domains.join("MainThread");

	std::fs::create_dir_all(&MainThread).expect("fixture main-thread dir");

	std::fs::write(
		MainThread.join("Matches.rs"),

		r#"pub fn Fn(MethodName:&str) -> bool {
	match MethodName {
		"MainThread.Read" => true,
		_ => false,
	}
}
"#,
	)
	.expect("fixture main-thread matches");

	std::fs::write(
		MainThread.join("CreateEffect.rs"),

		r#"pub fn Fn<R:Runtime>(MethodName:&str, Parameters:Value) -> Option<u32> {
	match MethodName {
		"MainThread.Read" => Some(1),
		_ => None,
	}
}
"#,
	)
	.expect("fixture main-thread create effect");

	let Child = MainThread.join("Child");

	std::fs::create_dir_all(&Child).expect("fixture main-thread child dir");

	std::fs::write(
		Child.join("Matches.rs"),

		r#"pub fn Fn(MethodName:&str) -> bool {
	match MethodName {
		"Child.Read" => true,
		_ => false,
	}
}
"#,
	)
	.expect("fixture child matches");

	std::fs::write(
		Child.join("CreateEffect.rs"),

		r#"pub fn Fn<R:Runtime>(MethodName:&str, Parameters:Value) -> Option<u32> {
	match MethodName {
		"Child.Read" => Some(1),
		_ => None,
	}
}
"#,
	)
	.expect("fixture child create effect");

	// `Utilities/` has no `Matches.rs` and `Utilities.rs` is skipped by name.
	let Utilities = Domains.join("Utilities");

	std::fs::create_dir_all(&Utilities).expect("fixture utilities dir");

	std::fs::write(Utilities.join("Helper.rs"), "pub fn Helper() {}\n")
		.expect("fixture utilities helper");

	std::fs::write(
		Domains.join("Utilities.rs"),

		r#"pub fn Matches(MethodName:&str) -> bool {
	match MethodName {
		"Utilities.Read" => true,
		_ => false,
	}
}

pub fn CreateEffect<R:Runtime>(MethodName:&str, Parameters:Value) -> Option<u32> {
	match MethodName {
		"Utilities.Read" => Some(1),
		_ => None,
	}
}
"#,
	)
	.expect("fixture utilities legacy");

	// `Domains/` has no `Matches.rs`, so its nested files are not domains.
	let DomainsDir = Domains.join("Domains");

	std::fs::create_dir_all(&DomainsDir).expect("fixture domains dir");

	std::fs::write(
		DomainsDir.join("Files.rs"),

		r#"pub fn Matches(MethodName:&str) -> bool {
	match MethodName {
		"Domains.Files" => true,
		_ => false,
	}
}
"#,
	)
	.expect("fixture nested files");

	let Rows = EffectClaims::Fn::Fn(&Domains, &Channel)
		.expect("fixture leaf layouts reflect");

	let Reflected:Vec<&str> = Rows
		.iter()
		.map(|Each| Each.Domain.as_str())
		.collect::<std::collections::BTreeSet<_>>()
		.into_iter()
		.collect();

	assert_eq!(
		Reflected,

		vec![
			"Leaf",

			"LeafArms",

			"LeafGenerated",

			"LeafRetired",

			"Legacy",

			"MainThread",

			"NoCreate",
		],

		"only top-level domain entries are reflected: {Rows:?}"
	);

	let Leaf:Vec<(&str, &str, bool)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "Leaf")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str(), Each.Known))
		.collect();

	assert_eq!(
		Leaf,

		vec![("Leaf.Read", "Exact", true), ("Leaf.Write", "Exact", true)],

		"a leaf Matches.rs predicate wins over its CreateEffect.rs arms and the thin router adds no duplicate rows: {Rows:?}"
	);

	let LeafArms:Vec<(&str, &str, bool)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "LeafArms")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str(), Each.Known))
		.collect();

	assert_eq!(
		LeafArms,

		vec![
			("LeafArms.Read", "Exact", true),

			("LeafArms.Write", "Exact", false)
		],

		"leaf CreateEffect.rs arms build the claims when the predicate has no literal: {Rows:?}"
	);

	let LeafGenerated:Vec<(&str, &str, bool)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "LeafGenerated")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str(), Each.Known))
		.collect();

	assert_eq!(
		LeafGenerated,

		vec![
			("LeafGenerated.Read", "Exact", true),

			("leaf:", "Prefix", false),

			("~leaf", "Suffix", false),

			("LeafGenerated.Gate", "Gate", false)
		],

		"leaf generated lookup keeps non-exact kinds and arms-backed exact rows while pruning retired exact rows: {Rows:?}"
	);

	let LeafRetired:Vec<(&str, &str, bool)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "LeafRetired")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str(), Each.Known))
		.collect();

	assert_eq!(
		LeafRetired,

		vec![
			("LeafRetired.Keep", "Exact", true),

			("leafretired:", "Prefix", false)
		],

		"a delegated Claims domain drops a retired exact row and keeps its backed exact and pattern rows: {Rows:?}"
	);

	let Legacy:Vec<(&str, &str, bool)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "Legacy")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str(), Each.Known))
		.collect();

	assert_eq!(
		Legacy,

		vec![("Legacy.Read", "Exact", true)],

		"a legacy flat domain still reflects its Matches/CreateEffect functions: {Rows:?}"
	);

	let MainThread:Vec<(&str, &str, bool)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "MainThread")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str(), Each.Known))
		.collect();

	assert_eq!(
		MainThread,

		vec![("MainThread.Read", "Exact", true)],

		"MainThread's leaf directory is reflected but its nested subdomain is not: {Rows:?}"
	);

	let NoCreate:Vec<(&str, &str, bool)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "NoCreate")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str(), Each.Known))
		.collect();

	assert_eq!(
		NoCreate,

		vec![("NoCreate.Read", "Exact", false)],

		"a leaf directory without CreateEffect.rs still reflects its Matches.rs predicate: {Rows:?}"
	);

	for Skipped in ["RouterOnly", "OldName", "Utilities", "Domains", "Child"] {
		assert!(
			Rows.iter().all(|Each| Each.Domain.as_str() != Skipped),

			"{Skipped} is not a domain: {Rows:?}"
		);
	}

	let _ = std::fs::remove_dir_all(&Base);
}

use std::path::PathBuf;

use LibraryRest::Fact::Upstream::EffectClaims;
