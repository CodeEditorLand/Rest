//! # CLI::Path::Parallel::Fn: build every entry whose joined path matches
//!
//! ## Contract
//!
//! - `Fn(Entry: Entry::Struct) -> Result<(), String>`: matches entries whose
//!   joined path ends with `Pattern` when it is a plain suffix, or against the
//!   glob it spells, builds each matched file concurrently with at most
//!   `Workers` in flight, prints a failed build to standard error, and passes
//!   successes to `Summary::Fn`.
//! - Refuses an invalid glob pattern: returns `Err` with the pattern and glob
//!   error.
//! - Refuses an entry that produced no file: it is not counted in the summary.
//! - `MUST` bound fan-out to `Workers`.
//!
//! ## Limits
//!
//! - Each `Build::Fn` compiles one file with the default compiler options.

use futures::stream::StreamExt;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::Build;
use crate::CLI::Path::Entry;
use crate::CLI::Path::Summary;

use super::Glob_Pattern;
use super::Workers;

/// Build every entry whose joined path matches the pattern, concurrently.
///
/// # Errors
///
/// Returns an error string when `Entry.Pattern` is not a valid glob.
pub async fn Fn(Entry:Entry::Struct) -> Result<(), String> {
	let Pattern = Entry.Pattern;

	let Output = Entry.Output;

	let Glob = match Glob_Pattern::Fn(&Pattern) {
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
			.buffer_unordered(Workers::Fn())
			.filter_map(|Each| async move { Each })
			.collect()
			.await;

		Eliminated
	});

	Ok(())
}
