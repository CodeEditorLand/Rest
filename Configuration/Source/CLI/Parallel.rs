//! # CLI::Parallel: the walk built concurrently
//!
//! ## What this is
//!
//! The concurrent order: entries are filtered by the glob pattern in
//! parallel, each match is built on the async runtime with at most one build
//! per core in flight, and the results are collected before the summary is
//! printed.
//!
//! ## Why it exists
//!
//! The walk is cheap and the build is not, so the filter runs across the
//! pool while the builds run as bounded tasks. Bounding the fan-out means a
//! large tree cannot open thousands of tasks at once: the next build starts
//! only when a slot frees, and every result reaches the summary.
//!
//! ## What it refuses
//!
//! - An empty entry: a path with no components has no parent to build, so it is
//!   dropped before the join.
//! - An unbounded fan-out: at most `Workers` builds run at once, so a wide tree
//!   does not spawn a task per file.
//! - A swallowed failure: a build that fails is reported on standard error.
//! - A second summary site: every branch ends in `CLI::Summary::Fn`.

use futures::stream::StreamExt;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::{
	Build,
	CLI::{Entry, Summary},
};

/// How many builds may run at once.
fn Workers() -> usize {
	match std::env::var("REST_WORKERS") {
		Ok(Value) => {
			match Value.trim().parse::<usize>() {
				Ok(Count) => {
					match Count {
						0 => Machine(),

						_ => Count,
					}
				},

				Err(_) => Machine(),
			}
		},

		Err(_) => Machine(),
	}
}

/// How many cores the machine reports.
fn Machine() -> usize {
	std::thread::available_parallelism()
		.map(|Each| Each.get())
		.unwrap_or(4)
		.max(1)
}

/// Build every entry whose joined path matches the pattern, concurrently.
pub async fn Fn(Entry:Entry::Struct) -> Result<(), String> {
	let Glob = (globset::Glob::new(&Entry.Pattern))
		.map_err(|Problem| {
			format!("invalid pattern `{}`: {}", Entry.Pattern, Problem)
		})?
		.compile_matcher();

	let Separator = Entry.Separator.to_string();

	let Matched:Vec<String> = Entry
		.Entry
		.into_par_iter()
		.filter_map(|One| {
			let Joined = One.join(&Separator);

			match Glob.is_match(&Joined) {
				true => {
					match One.len() {
						0 => None,

						Length => Some(One[0..Length - 1].join(&Separator)),
					}
				},

				false => None,
			}
		})
		.collect();

	let Output:Vec<(String, String)> = futures::stream::iter(Matched)
		.map(|Each| {
			async move {
				match Build::Fn(&Each).await {
					Ok(Build) => Some((Each, format!("{:?}", Build))),

					Err(Cause) => {
						eprintln!("Cannot Build for {}: {}", Each, Cause);

						None
					},
				}
			}
		})
		.buffer_unordered(Workers())
		.filter_map(|Each| async move { Each })
		.collect()
		.await;

	Summary::Fn(Output);

	Ok(())
}
