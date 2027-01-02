//! # Test::EffectClaims::WarmStoreAppendsNewArmsAsExact: pure policy reflection: warm Store rows are never read and current `CreateEffect` arms are reflected fresh; retired exact and non-literal pattern claims never appear

/// Pure policy reflection: warm Store rows are never read, current CreateEffect
/// arms (including nested family constructors) are reflected fresh, a retired
/// Store exact claim never appears, and pattern claims come only from literal
/// Matches predicate forms.
#[test]
pub fn Fn() {
	let Base = Scratch::Dir::Fn("effect-claims", "warm-store");

	let Domains = Base.join(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
	);

	let Webview = Domains.join("Webview");

	let Nested = Webview.join("Nested");

	let PolicyProbe = Domains.join("PolicyProbe");

	std::fs::create_dir_all(&Nested).expect("fixture dirs");

	std::fs::create_dir_all(&PolicyProbe).expect("fixture policy probe dir");

	std::fs::write(
		Webview.join("Matches.rs"),
		r#"pub fn Fn(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Webview").contains(&MethodName)
}
"#,
	)
	.expect("fixture leaf matches");

	std::fs::write(
		Webview.join("CreateEffect.rs"),

		r#"pub fn Fn<R:Runtime>(MethodName:&str, Parameters:Value) -> Option<u32> {
	match MethodName {
		"webview.customEditor.create" | "webview.customEditor.backup" | "webview.customEditor.resolveOutline" | "webview.customEditor.resolveNavigation" => Some(1),
		_ => None,
	}
}
"#,
	)
	.expect("fixture leaf create effect");

	std::fs::write(
		Nested.join("CreateEffect.rs"),
		r#"pub fn Fn(MethodName:&str, Parameters:Value) -> Option<u32> {
	match MethodName {
		"webview.customEditor.revealSymbol" => Some(1),
		_ => None,
	}
}
"#,
	)
	.expect("fixture nested create effect");

	std::fs::write(
		PolicyProbe.join("Matches.rs"),
		r#"pub fn Fn(MethodName:&str) -> bool {
	MethodName.starts_with("policy.")
}
"#,
	)
	.expect("fixture policy probe matches");

	std::fs::write(
		PolicyProbe.join("CreateEffect.rs"),
		r#"pub fn Fn(MethodName:&str, Parameters:Value) -> Option<u32> {
	match MethodName {
		"PolicyProbe.Read" => Some(1),
		_ => None,
	}
}
"#,
	)
	.expect("fixture policy probe create effect");

	let Channel = Base.join("Channel.rs");

	std::fs::write(
		&Channel,

		"DefineChannels! {\n\tWebviewCreate => \"webview:customEditor:create\",\n\tWebviewBackup => \"webview:customEditor:backup\",\n\tWebviewResolveOutline => \"webview:customEditor:resolveOutline\",\n\tWebviewResolveNavigation => \"webview:customEditor:resolveNavigation\",\n\tWebviewRevealSymbol => \"webview:customEditor:revealSymbol\",\n\tPolicyProbeRead => \"policy:read\",\n}\n",
	)
	.expect("fixture channel");

	let Store_Path =
		Base.join(Common::Profile::Layout::Build::StoreFile::Const);

	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).expect("store dir");
	}

	// A previous store generation holds a retired exact claim and pattern rows;
	// the canonical policy owner must not read them.
	Store::Upstream::EffectClaim::Write(
		&Store_Path,
		&[
			Store::Upstream::EffectClaim::Type {
				Domain: String::from("Webview"),

				Method: String::from("webview.customEditor.create"),

				Kind: String::from("Exact"),

				Known: true,
			},
			Store::Upstream::EffectClaim::Type {
				Domain: String::from("Webview"),

				Method: String::from("webview.customEditor.retired"),

				Kind: String::from("Exact"),

				Known: true,
			},
			Store::Upstream::EffectClaim::Type {
				Domain: String::from("Webview"),

				Method: String::from("webview."),

				Kind: String::from("Prefix"),

				Known: false,
			},
			Store::Upstream::EffectClaim::Type {
				Domain: String::from("Webview"),

				Method: String::from("*"),

				Kind: String::from("Gate"),

				Known: false,
			},
		],
	)
	.expect("warm store claims");

	let Rows = EffectClaims::Fn::Fn(&Domains, &Channel)
		.expect("warm fixture reflects");

	let WebviewRows: Vec<(&str, &str, bool)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "Webview")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str(), Each.Known))
		.collect();

	assert!(
		!WebviewRows
			.iter()
			.any(|(Method, ..)| *Method == "webview.customEditor.retired"),
		"a warm-store retired exact claim must never be read: {WebviewRows:?}"
	);

	for New_Arm in [
		"webview.customEditor.backup",
		"webview.customEditor.resolveOutline",
		"webview.customEditor.resolveNavigation",
		"webview.customEditor.revealSymbol",
	] {
		assert!(
			WebviewRows.iter().any(|(Method, Kind, Known)| {
				*Method == New_Arm && *Kind == "Exact" && *Known
			}),
			"current policy must reflect {New_Arm} as a known Exact claim: {WebviewRows:?}"
		);
	}

	assert_eq!(
		WebviewRows
			.iter()
			.filter(|(Method, Kind, _)| {
				*Method == "webview.customEditor.create" && *Kind == "Exact"
			})
			.count(),
		1,
		"current exact claim must not be duplicated: {WebviewRows:?}"
	);

	assert!(
		!WebviewRows.iter().any(|(Method, Kind, _)| {
			*Method == "webview." && *Kind == "Prefix"
		}),
		"a previous-store prefix must not leak into the pure policy: {WebviewRows:?}"
	);

	assert!(
		!WebviewRows
			.iter()
			.any(|(Method, Kind, _)| *Method == "*" && *Kind == "Gate"),
		"a previous-store gate must not leak into the pure policy: {WebviewRows:?}"
	);

	let PolicyRows: Vec<(&str, &str, bool)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "PolicyProbe")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str(), Each.Known))
		.collect();

	assert!(
		PolicyRows.iter().any(|(Method, Kind, Known)| {
			*Method == "policy." && *Kind == "Prefix" && !*Known
		}),
		"literal predicate forms are the policy pattern-claim source: {PolicyRows:?}"
	);

	assert!(
		PolicyRows.iter().any(|(Method, Kind, Known)| {
			*Method == "PolicyProbe.Read" && *Kind == "Exact" && *Known
		}),
		"constructor arms resolve against the channel wires: {PolicyRows:?}"
	);

	Scratch::Clean::Fn(&Base);
}

use LibraryRest::Fact::Upstream::EffectClaims;
use TestSupport::Scratch;
