/// Warm-store reflection prunes retired exact claims and appends newly added
/// CreateEffect arms (including nested family constructors) as Exact.
#[test]
pub fn Fn() {
	let Base = Scratch::Dir::Fn("effect-claims", "warm-store");

	let Domains = Base.join(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
	);

	let Webview = Domains.join("Webview");

	let Nested = Webview.join("Nested");

	std::fs::create_dir_all(&Nested).expect("fixture dirs");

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

	let Channel = Base.join("Channel.rs");

	std::fs::write(
		&Channel,
		"DefineChannels! {\n\tWebviewCreate => \"webview:customEditor:create\",\n\tWebviewBackup => \"webview:customEditor:backup\",\n\tWebviewResolveOutline => \"webview:customEditor:resolveOutline\",\n\tWebviewResolveNavigation => \"webview:customEditor:resolveNavigation\",\n\tWebviewRevealSymbol => \"webview:customEditor:revealSymbol\",\n}\n",
	)
	.expect("fixture channel");

	let Store_Path =
		Base.join(Common::Profile::Layout::Build::StoreFile::Const);

	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).expect("store dir");
	}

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
		"retired exact claim must be pruned: {WebviewRows:?}"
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
			"warm store must append {New_Arm} as a known Exact claim: {WebviewRows:?}"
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
		"existing exact claim must not be duplicated: {WebviewRows:?}"
	);

	assert!(
		WebviewRows.iter().any(|(Method, Kind, _)| {
			*Method == "webview." && *Kind == "Prefix"
		}),
		"prefix claim must be kept: {WebviewRows:?}"
	);

	assert!(
		WebviewRows
			.iter()
			.any(|(Method, Kind, _)| *Method == "*" && *Kind == "Gate"),
		"gate claim must be kept: {WebviewRows:?}"
	);

	Scratch::Clean::Fn(&Base);
}

use LibraryRest::Fact::Upstream::EffectClaims;
use TestSupport::Scratch;
