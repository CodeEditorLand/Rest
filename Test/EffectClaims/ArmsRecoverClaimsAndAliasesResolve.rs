//! # Test::EffectClaims::ArmsRecoverClaimsAndAliasesResolve: legacy flat and leaf-directory domains whose predicates read generated `Claims` (no literal) still have their `CreateEffect` arms reflected, and dotted aliases resolve

/// Legacy flat and leaf-directory domains whose predicates read generated
/// `Claims` (no literal) still have their `CreateEffect` arms reflected, and
/// dotted aliases resolve.
#[test]
pub fn Fn() {
	let Base = Scratch::Dir::Fn("effect-claims", "arms");

	let Domains =
		Base.join("Configuration/Source/Track/Effect/CreateEffectForRequest");

	std::fs::create_dir_all(&Domains).expect("fixture dir");

	std::fs::write(
		Domains.join("Probe.rs"),
		r#"pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Probe").contains(&MethodName)
}

pub fn CreateEffect(MethodName:&str) -> Option<u32> {
	match MethodName {
		"Probe.Read" | "Probe.Write" => Some(1),
		_ => None,
	}
}
"#,
	)
	.expect("fixture domain");

	let LeafProbe = Domains.join("LeafProbe");

	std::fs::create_dir_all(&LeafProbe).expect("fixture leaf dir");

	std::fs::write(
		LeafProbe.join("Matches.rs"),
		r#"pub fn Fn(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("LeafProbe").contains(&MethodName)
}
"#,
	)
	.expect("fixture leaf matches");

	std::fs::write(
		LeafProbe.join("CreateEffect.rs"),
		r#"pub fn Fn<R:Runtime>(MethodName:&str, Parameters:Value) -> Option<u32> {
	match MethodName {
		"LeafProbe.Read" | "LeafProbe.Write" => Some(1),
		_ => None,
	}
}
"#,
	)
	.expect("fixture leaf create effect");

	let Channel = Base.join("Channel.rs");

	std::fs::write(
		&Channel,

		"DefineChannels! {\n	ProbeRead => \"probe:read\",\n	LeafProbeRead => \"leafprobe:read\",\n}\n",
	)
	.expect("fixture channel");

	let Rows =
		EffectClaims::Fn::Fn(&Domains, &Channel).expect("fixture reflects");

	let Probe: Vec<(&str, bool)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "Probe")
		.map(|Each| (Each.Method.as_str(), Each.Known))
		.collect();

	assert_eq!(
		Probe,
		vec![("Probe.Read", true), ("Probe.Write", false)],
		"legacy arms build the claims and normalise the alias: {Rows:?}"
	);

	let LeafProbe: Vec<(&str, bool)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "LeafProbe")
		.map(|Each| (Each.Method.as_str(), Each.Known))
		.collect();

	assert_eq!(
		LeafProbe,
		vec![("LeafProbe.Read", true), ("LeafProbe.Write", false)],
		"leaf arms build the claims and normalise the alias: {Rows:?}"
	);

	Scratch::Clean::Fn(&Base);
}

use std::path::PathBuf;

use LibraryRest::Fact::Upstream::EffectClaims;
use TestSupport::Scratch;
