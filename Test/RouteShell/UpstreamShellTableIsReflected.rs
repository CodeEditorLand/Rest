/// Reflect Sky's `ShellTable` and assert its representative rows.
#[test]
pub fn Fn() {
	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../Sky/Source/Shell/RouteShell/Value/ShellTable.ts");

	let Rows = RouteShell::Fn::Fn(&Path).expect("the Sky shell table is reflected");

	assert!(Rows.len() >= 10, "the whole table is reflected: {}", Rows.len());

	assert!(
		Rows.iter().all(|Each| !Each.Origin.is_empty()),
		"every row carries its upstream origin"
	);

	assert!(
		Rows.iter().all(|Each| {
			Each.Origin
				.starts_with(
					"Element/Sky/Source/Shell/RouteShell/Value/ShellTable.ts:",
				)
		}),
		"every origin names the Sky shell table file"
	);

	let Browser = Rows
		.iter()
		.find(|Each| Each.Variant == "Browser")
		.expect("the Browser row is reflected");

	assert_eq!(Browser.RouteID, "R1");

	assert_eq!(Browser.Page, "/Browser");

	assert_eq!(Browser.Desktop, "browser");

	assert!(Browser.Routes.iter().any(|Each| Each == "R1"));

	let Mountain = Rows
		.iter()
		.find(|Each| Each.Variant == "Mountain")
		.expect("the Mountain row is reflected");

	assert_eq!(Mountain.RouteID, "R3");

	assert_eq!(Mountain.Desktop, "desktop");

	assert_eq!(
		Rows.iter()
			.find(|Each| Each.Variant == "Node")
			.expect("the Node row is reflected")
			.RouteID,
		"R33"
	);

	let Bundled = Rows
		.iter()
		.find(|Each| Each.Variant == "Bundled/Browser")
		.expect("the Bundled/Browser row is reflected");

	assert!(Bundled.Boot);

	assert_eq!(Bundled.PackName, "browser");
}

use std::path::PathBuf;

use LibraryRest::Fact::Upstream::RouteShell;
