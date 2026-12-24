//! # CLI::Run::Build::Watch::Mount::Resolve: map one request path to a file
//!
//! ## Contract
//!
//! - `Fn(Mounts, Request_Path) -> Option<PathBuf>`: strips the query and
//!   fragment, rejects `..` segments and rooted paths, normalizes the
//!   workbench spellings, maps `/` to `index.html`, and matches the longest
//!   mounted `Url` prefix; `None` when nothing owns the path or the request
//!   names a directory.
//!
//! ## Limits
//!
//! - Does not verify that a resolved path stays inside the mounted directory
//!   beyond rejecting traversal and rooted paths.

use std::path::PathBuf;

use super::Normalize;
use super::Struct as Entry;

/// Map one request path (path + optional query) to the file it names.
pub fn Fn(Mounts:&[Entry], Request_Path:&str) -> Option<PathBuf> {
	let Without_Query = match Request_Path.find(['?', '#']) {
		Some(At) => &Request_Path[..At],

		None => Request_Path,
	};

	if Without_Query.is_empty() {
		return None;
	}

	// Reject traversal before any join. On Windows `\` is a path separator
	// too, so a `..` segment hidden behind `\` must not reach `Path::join`.
	if Without_Query
		.split(|Each:char| Each == '/' || Each == std::path::MAIN_SEPARATOR)
		.any(|Each| Each == "..")
	{
		return None;
	}

	let Relative = Normalize::Fn(Without_Query.trim_start_matches('/'));

	let Relative = match Relative.is_empty() {
		true => String::from("index.html"),

		false => Relative,
	};

	let Relative = Relative.as_str();

	// Longest prefix wins so `Static/Application/vs` beats `Static`.
	let mut Best:Option<(&Entry, &str)> = None;

	for Entry in Mounts {
		let Url = Entry.Url.trim_end_matches('/');

		if Relative == Url {
			Best = match Best {
				Some((Current, _)) if Current.Url.len() >= Entry.Url.len() => {
					Best
				},

				_ => Some((Entry, "")),
			};

			continue;
		}

		if let Some(Rest) = Relative.strip_prefix(&format!("{Url}/")) {
			Best = match Best {
				Some((Current, _)) if Current.Url.len() >= Entry.Url.len() => {
					Best
				},

				_ => Some((Entry, Rest)),
			};
		}
	}

	let (Entry, Rest) = Best?;

	// A rooted path or a Windows drive prefix would make `Path::join`
	// discard the mount root; refuse it so a request cannot escape the
	// mounted tree.
	let Rooted =
		std::path::Path::new(Rest).components().next().is_some_and(|Each| {
			matches!(
				Each,
				std::path::Component::Prefix(_) | std::path::Component::RootDir
			)
		});

	if Rooted {
		return None;
	}

	let Resolved = match Rest.is_empty() {
		true => Entry.Path.clone(),

		false => Entry.Path.join(Rest),
	};

	match Resolved.is_file() {
		true => Some(Resolved),

		false => None,
	}
}
