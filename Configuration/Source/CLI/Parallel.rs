//! # CLI::Parallel: the walk built concurrently
//!
//! ## Contract
//!
//! - `Fn(Entry: Entry::Struct) -> Result<(), String>`: matches entries whose
//!   joined path ends with `Pattern` when it is a plain suffix, or against the
//!   glob it spells when it carries glob metacharacters (`*`, `?`, `[`, `{`),
//!   builds each matched file concurrently with at most `Workers` in flight,
//!   prints a failed build to standard error, and passes successes to
//!   `Summary::Fn`.
//! - Refuses an invalid glob pattern: returns `Err` with the pattern and glob
//!   error (mechanism: `Result`).
//! - Refuses an entry that produced no file: it is not counted in the summary
//!   (mechanism: `Built.is_empty()` check).
//! - `MUST` bound fan-out to `Workers` (mechanism:
//!   `buffer_unordered(Workers())`).
//!
//! ## Limits
//!
//! - Each `Build::Fn` compiles one file with the default compiler options; the
//!   `compile` verb is the one that takes explicit flags.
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

/// Whether the pattern is a glob rather than a plain suffix.
fn Glob_Pattern(Pattern:&str) -> bool { Pattern.contains(['*', '?', '[', '{']) }

/// Build every entry whose joined path matches the pattern, concurrently.
///
/// # Errors
///
/// Returns an error string when `Entry.Pattern` is not a valid glob.
pub async fn Fn(Entry:Entry::Struct) -> Result<(), String> {
	let Pattern = Entry.Pattern;

	let Output = Entry.Output;

	let Glob = match Glob_Pattern(&Pattern) {
		true => {
			Some(
				(globset::Glob::new(&Pattern))
					.map_err(|Problem| {
						format!("invalid pattern `{}`: {}", Pattern, Problem)
					})?
					.compile_matcher(),
			)
		},

		false => None,
	};

	let Separator = Entry.Separator.to_string();

	let Matched:Vec<String> = Entry
		.Entry
		.into_par_iter()
		.filter_map(|One| {
			let Joined = One.join(&Separator);

			let Matches = match &Glob {
				Some(Glob) => Glob.is_match(&Joined),

				None => Joined.ends_with(&Pattern),
			};

			match Matches {
				true => Some(Joined),

				false => None,
			}
		})
		.collect();

	Summary::Fn({
		let Eliminated:Vec<(String, String)> = futures::stream::iter(Matched)
			.map(|Each| {
				let Output = Output.clone();

				async move {
					match Build::Fn(&Each, Some(Output.as_str())).await {
						Ok(Built) => {
							match Built.is_empty() {
								true => {
									eprintln!(
										"Cannot Build for {}: no file \
										 produced",
										Each
									);

									None
								},

								false => Some((Each, format!("{:?}", Built))),
							}
						},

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
