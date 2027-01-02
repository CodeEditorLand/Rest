//! # Test::RouteShell::UpstreamShellTableIsReflected: project the canonical shell table and assert its representative rows

/// Project the canonical shell table and assert its representative rows.
#[test]
pub fn Fn() {
	let Rows =
		RouteShell::Fn::Fn().expect("the canonical shell table is projected");

	assert!(!Rows.is_empty(), "the canonical shell table is projected");

	assert!(
		Rows.iter().all(|Each| {
			Each.Origin.starts_with("Common::Domain::RouteShell::Table::Const#")
		}),
		"every row carries its canonical origin"
	);

	assert!(
		Rows.iter().all(|Each| {
			Common::Domain::Route::Routes::Find::Fn(&Each.RouteID).is_some()
		}),
		"every row names a known canonical route"
	);

	let Browser = Rows
		.iter()
		.find(|Each| Each.Variant == "Browser")
		.expect("the Browser row is projected");

	assert_eq!(Browser.RouteID, "R1");

	assert_eq!(Browser.Page, "/Browser");

	assert_eq!(Browser.Desktop, "browser");

	assert!(Browser.Routes.iter().any(|Each| Each == "R1"));

	let Mountain = Rows
		.iter()
		.find(|Each| Each.Variant == "Mountain")
		.expect("the Mountain row is projected");

	assert_eq!(Mountain.RouteID, "R3");

	assert_eq!(Mountain.Desktop, "desktop");

	assert_eq!(
		Rows.iter()
			.find(|Each| Each.Variant == "Node")
			.expect("the Node row is projected")
			.RouteID,
		"R33"
	);

	let Bundled = Rows
		.iter()
		.find(|Each| Each.Variant == "Bundled/Browser")
		.expect("the Bundled/Browser row is projected");

	assert!(Bundled.Boot);

	assert_eq!(Bundled.PackName, "browser");
}

use LibraryRest::Fact::Upstream::RouteShell;
