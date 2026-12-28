//! # Bundle::AssetGraph::Classify: kind, MIME and route of one asset path
//!
//! ## Contract
//!
//! - `Fn(<Relative>) -> (&'static str, &'static str, &'static str)`: returns
//!   `(Kind, MIME, Route)` for one root-relative path, slash-normalised and
//!   matched ASCII case-insensitively.
//! - `MIME` is the bare type from the shared `Hosted::MIME` table
//!   (`application/octet-stream` for an unknown extension); `Kind` is derived
//!   from that MIME type (`text/html` -> `document`, `application/javascript`
//!   -> `script`, `text/css` -> `style`, `font/*` -> `font`, `image/*` ->
//!   `image`, `application/wasm` -> `wasm`, `application/json` -> `json`) with
//!   path-name overrides for `nls`, `product`, `worker` and `.map` `sourcemap`,
//!   and `asset` otherwise; `Route` is `no-content` for `.map`, `css-shim` for
//!   workbench CSS under `Static/Application/`, and otherwise the kind.
//!
//! ## Limits
//!
//! - Pure path classification: it does not read the file, strip a query string,
//!   or verify the extension matches the bytes.
//! - The kind table is not a second extension list: extensions resolve through
//!   `Hosted::MIME` and only the path-name rules (`nls`, `product`, `worker`,
//!   `.map`) are checked separately.
//! - `nls` covers `vs/nls.js` (at the root or under any prefix, e.g.
//!   `Static/Application/vs/nls.js`) and root `nls.*.js`/`nls.*.json`;
//!   `product` covers any `product.json`; `worker` covers
//!   `*worker.js`/`*workermain.js`.

/// The generic kind, bare MIME type and embedded route of one asset path.
pub fn Fn(Relative:&str) -> (&'static str, &'static str, &'static str) {

	let Normalised = Hosted::Path::Slash::Fn(Relative);

	let Lower = Normalised.to_ascii_lowercase();

	let Name = Lower.rsplit('/').next().unwrap_or("");

	let MIME = Hosted::MIME::Bare::Fn(
		Hosted::MIME::FromPath::Fn(std::path::Path::new(&Lower))
			.unwrap_or("application/octet-stream"),
	);

	let Kind = Kind_Of(&Lower, Name, MIME);

	let Route = Route_Of(&Lower, Kind);

	(Kind, MIME, Route)
}

/// The generic asset kind of one lowercase path, its final name and its MIME.
fn Kind_Of(Lower:&str, Name:&str, MIME:&'static str) -> &'static str {

	if Lower == "vs/nls.js"
		|| Lower.ends_with("/vs/nls.js")

		|| (Name.starts_with("nls.")
			&& (Lower.ends_with(".js") || Lower.ends_with(".json")))

	{
		return "nls";
	}

	if Name == "product.json" {
		return "product";
	}

	if Lower.ends_with(".js")

		&& (Name.ends_with("worker.js") || Name.ends_with("workermain.js"))

	{
		return "worker";
	}

	if Lower.ends_with(".map") {
		return "sourcemap";
	}

	match MIME {
		"text/html" => "document",

		"application/javascript" => "script",

		"text/css" => "style",

		"application/wasm" => "wasm",

		"application/json" => "json",

		Other if Other.starts_with("font/") => "font",

		Other if Other.starts_with("image/") => "image",

		_ => "asset",
	}
}

/// The embedded route of one lowercase path and its kind.
fn Route_Of(Lower:&str, Kind:&'static str) -> &'static str {

	if Lower.ends_with(".map") {
		return "no-content";
	}

	if Lower.ends_with(".css") && Lower.starts_with("static/application/") {
		return "css-shim";
	}

	Kind
}
