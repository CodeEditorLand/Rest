//! # Rewrite::Pass::Static::Files: rewrite the compiled Node web client server so `/Static/*` requests reach the Rest tree through the same resolver the bundled shell uses

/// Rewrite the compiled Node web client server so `/Static/*` requests reach
/// the Rest tree through the same resolver the bundled shell uses.
pub fn Fn(Root: &Path, Skip: bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root.join("vs/server/node/webClientServer.js");

	let Ok(Text) = Hosted::Scan::File::Text(&Path) else {
		return Report::default();
	};

	let Text: &str = Text.as_ref();

	if Text.contains(Marker) {
		return Report { Unchanged: 1, ..Report::default() };
	}

	let Some(Handle) = Text.find("handle(req, res, parsedUrl, pathname)")
	else {
		println!(
			"warn\tstatic: {} carries no handle(req, res, parsedUrl, \
			 pathname) method; nothing was rewritten",
			Path.display()
		);

		return Report { Unchanged: 1, ..Report::default() };
	};

	let Some(Try_Offset) = Text[Handle..].find("try {") else {
		println!(
			"warn\tstatic: {} handle method carries no try block; nothing \
			 was rewritten",
			Path.display()
		);

		return Report { Unchanged: 1, ..Report::default() };
	};

	let Resolver = crate::Rewrite::Contract::Live_Compiled::Fn(
		"Static",
		"Alias",
		crate::Rewrite::Macro::Compiled::Compiled!("Static", "Alias"),
	);

	if Resolver.trim().is_empty() {
		println!(
			"warn\tstatic: the compiled Static/Alias resolver is empty; \
			 nothing was rewritten"
		);

		return Report { Unchanged: 1, ..Report::default() };
	}

	let Insert_At = Handle + Try_Offset + "try {".len();

	let Injection = "\n\t\t\tconst LandStaticPath = ResolveStaticPath(pathname);\n\t\t\tif (LandStaticPath) {\n\t\t\t\treturn this._handleStatic(req, res, LandStaticPath);\n\t\t\t}\n";

	let mut Next = String::with_capacity(
		Text.len() + Marker.len() + Injection.len() + Resolver.len() + 8,
	);

	Next.push_str(Marker);

	Next.push('\n');

	Next.push_str(&Text[..Insert_At]);

	Next.push_str(Injection);

	Next.push_str(&Text[Insert_At..]);

	if !Next.ends_with('\n') {
		Next.push('\n');
	}

	Next.push_str(&Resolver);

	if !Next.ends_with('\n') {
		Next.push('\n');
	}

	match Hosted::File::Writes::WriteChanged::Fn(&Path, &Next) {
		Ok(true) => {
			let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);

			Report { Written: vec![Path], Unchanged: 0, Refused: Vec::new() }
		},

		Ok(false) => Report { Unchanged: 1, ..Report::default() },

		Err(Cause) => {
			Report {
				Refused: vec![format!("{}: {Cause}", Path.display())],
				..Report::default()
			}
		},
	}
}

use std::path::{Path, PathBuf};

use crate::Rewrite::Pass::Static::{
	Marker::Const as Marker,
	Report::StaticReportRow as Report,
};
