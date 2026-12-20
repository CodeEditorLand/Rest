//! # CLI::Parallel: the walk built concurrently
//!
//! ## Contract
//!
//! - `Fn(Entry: Entry::Struct) -> Result<(), String>`: compiles the pattern
//!   into a glob, filters entries whose joined path matches it in parallel,
//!   builds each matched parent concurrently with at most `Workers` in flight,
//!   prints a failed build to standard error, and passes successes to
//!   `Summary::Fn`.
//! - Refuses an invalid pattern: returns `Err` with the pattern and glob error
//!   (mechanism: `Result`).
//! - Refuses an empty entry: a path with no components has no parent and is
//!   dropped before the join (mechanism: `match One.len()`).
//! - `MUST` bound fan-out to `Workers` (mechanism:
//!   `buffer_unordered(Workers())`).
//!
//! ## Limits
//!
//! - `Build::Fn` currently compiles nothing and returns an empty map; the
//!   results only carry its debug text.
//! - `Workers` is `REST_WORKERS` when a positive integer, otherwise machine
//!   parallelism (default 4, minimum 1).

use futures::stream::StreamExt;

use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::{
	Build,
	CLI::{Entry, Summary},
};

/// How many builds may run at once: `REST_WORKERS` when positive, otherwise
/// the machine's parallelism.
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
///
/// # Errors
///
/// Returns an error string when `Entry.Pattern` is not a valid glob.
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

	Summary::Fn({
		let Eliminated:Vec<(String, String)> = futures::stream::iter(Matched)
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

		Eliminated
	});

	Ok(())
}
