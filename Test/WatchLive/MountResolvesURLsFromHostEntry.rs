//! # Test::WatchLive::MountResolvesURLsFromHostEntry: the mount table comes from `Store::Interface::Host::Declaration::Entry::Host_Entry` and maps URLs to the working tree, refusing misses and traversal

/// The mount table comes from
/// `Store::Interface::Host::Declaration::Entry::Host_Entry` and maps URLs to
/// the working tree, refusing misses and traversal.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Land = Directory.path();

	let Write = |Relative: &str, Text: &str| {
		let At = Land.join(Relative);

		std::fs::create_dir_all(At.parent().expect("parent")).expect("mkdir");

		std::fs::write(&At, Text).expect("write");
	};

	Write("Element/Sky/Target/index.html", "<html><body></body></html>");

	Write(
		"Element/Rest/Target/Microsoft/VSCode/out/vs/x.js",
		"export const X = 1;\n",
	);

	Write(
		"Element/Rest/Target/Microsoft/VSCode/extensions.manifest.json",
		"{\"count\":0,\"extensions\":[]}",
	);

	Write(
		"Element/Rest/Target/Microsoft/VSCode/node_modules/pkg/index.js",
		"export {};\n",
	);

	Write("Element/Rest/Target/Microsoft/VSCode/x.js", "outside\n");

	let Outside = Land.join("outside.js");

	std::fs::write(&Outside, "outside\n").expect("write");

	let Mounts = Mount::Table::Fn(Land);

	let Root =
		Mount::Resolve::Fn(&Mounts, "/").expect("/ resolves to index.html");

	assert!(
		Root.ends_with("Element/Sky/Target/index.html"),
		"root path: {}",
		Root.display()
	);

	let Module =
		Mount::Resolve::Fn(&Mounts, "/Static/Application/vs/x.js?cache=1")
			.expect("asset resolves");

	assert!(
		Module.ends_with("Element/Rest/Target/Microsoft/VSCode/out/vs/x.js"),
		"asset path: {}",
		Module.display()
	);

	let Manifest =
		Mount::Resolve::Fn(&Mounts, "/Static/extensions.manifest.json")
			.expect("builtin manifest resolves");

	assert!(
		Manifest.ends_with(
			"Element/Rest/Target/Microsoft/VSCode/extensions.manifest.json"
		),
		"manifest path: {}",
		Manifest.display()
	);

	let Addon =
		Mount::Resolve::Fn(&Mounts, "/Static/node_modules/pkg/index.js")
			.expect("node_modules alias resolves");

	assert!(
		Addon.ends_with(
			"Element/Rest/Target/Microsoft/VSCode/node_modules/pkg/index.js"
		),
		"node_modules path: {}",
		Addon.display()
	);

	let Out = Mount::Resolve::Fn(&Mounts, "/Static/Application/out/vs/x.js")
		.expect("out/ prefix resolves");

	assert!(
		Out.ends_with("Element/Rest/Target/Microsoft/VSCode/out/vs/x.js"),
		"out path: {}",
		Out.display()
	);

	assert!(
		Mount::Resolve::Fn(&Mounts, "/nope.js").is_none(),
		"a miss is None (no HTML fallback)"
	);

	assert!(
		Mount::Resolve::Fn(&Mounts, "/Static/Application/vs/../../x.js")
			.is_none(),
		"traversal is refused"
	);

	assert!(
		Mount::Resolve::Fn(&Mounts, "/Static/Application/vs/..\\..\\x.js")
			.is_none(),
		"backslash traversal is refused"
	);

	assert!(
		Mount::Resolve::Fn(
			&Mounts,
			&format!(
				"/Static/Application/vs//{}",
				Outside.to_string_lossy().replace('\\', "/")
			)
		)
		.is_none(),
		"a rooted path after the mount is refused"
	);
}

use std::time::Duration;

use clap::Parser;
use LibraryRest::{
	CLI::{
		Parser::Root as CLIRoot,
		Run::Build::Watch::{
			Inject,
			Mount,
			Pipeline,
			Reload,
			Root as WatchRoot,
		},
	},
	Rewrite,
};
