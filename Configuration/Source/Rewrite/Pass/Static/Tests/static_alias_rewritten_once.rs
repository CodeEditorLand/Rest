//! # Rewrite::Pass::Static::Tests::static_alias_rewritten_once: the pass routes `/Static/*` through the resolver once, then reports the module unchanged

/// The pass routes `/Static/*` through the resolver once, then reports the
/// module unchanged.
#[test]
fn static_alias_rewritten_once() {
	let Dir = std::env::temp_dir()
		.join(format!("rest-static-alias-rewrite-{}", std::process::id()));

	let Path = Dir.join("vs/server/node/webClientServer.js");

	let _ = std::fs::remove_dir_all(&Dir);

	std::fs::create_dir_all(Path.parent().unwrap()).unwrap();

	std::fs::write(
		&Path,
		"export const STATIC_PATH = `/static`;\n\
		 let WebClientServer = class {\n\
		 \tasync handle(req, res, parsedUrl, pathname) {\n\
		 \t\ttry {\n\
		 \t\t\tif (pathname === `${STATIC_PATH}/manifest.json`) {\n\
		 \t\t\t\treturn await this._handleManifest(req, res);\n\
		 \t\t\t}\n\
		 \t\t\treturn serveError(req, res, 404, \"Not found.\");\n\
		 \t\t} catch (error) {\n\
		 \t\t\treturn serveError(req, res, 500, \"Internal Server Error.\");\n\
		 \t\t}\n\
		 \t}\n\
		 };\n",
	)
	.unwrap();

	let First = Files(&Dir, false);

	assert_eq!(First.Written.len(), 1, "first run rewrites the server module");

	assert_eq!(First.Unchanged, 0);

	let Text = std::fs::read_to_string(&Path).unwrap();

	assert!(Text.contains(Marker), "the rewritten module carries the marker");

	assert!(
		Text.contains("const LandStaticPath = ResolveStaticPath(pathname);"),
		"the handle method resolves the `/Static/*` pathname first"
	);

	assert!(
		Text.contains("return this._handleStatic(req, res, LandStaticPath);"),
		"a mapped pathname is served by the upstream static handler"
	);

	assert!(
		Text.contains("ResolveStaticPath ="),
		"the compiled alias resolver is appended to the server module"
	);

	assert_eq!(Text.matches(Marker).count(), 1, "the marker is written once");

	let Second = Files(&Dir, false);

	assert_eq!(Second.Written.len(), 0, "second run is a no-op");

	assert_eq!(Second.Unchanged, 1);

	let _ = std::fs::remove_dir_all(&Dir);
}

use crate::Rewrite::Pass::Static::{
	Files::Fn as Files,
	Marker::Const as Marker,
};
