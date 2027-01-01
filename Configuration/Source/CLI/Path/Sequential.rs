//! # CLI::Path::Sequential: the walk built in order
//!
//! ## Contract
//!
//! - `Fn(Entry: Entry::PathEntryRow)`: selects entries whose whole last component
//!   ends with `Pattern`, awaits one `Build::Fn` future per entry through
//!   `join_all`, and passes successful results to `Summary::Fn`.
//! - Refuses an entry that matches only by a non-suffix comparison: the test is
//!   `Last.ends_with(Pattern)` on the whole last component.
//! - Refuses a silent build failure: a failure is printed to standard error and
//!   dropped from the summary; an entry that produced no file is not counted.
//! - `MUST` end in `CLI::Path::Summary::Fn` (mechanism: single call site).
//!
//! ## Limits
//!
//! - `join_all` polls the build futures concurrently even though the name says
//!   sequential; each `Build::Fn` compiles one file.
//! - The pattern is a suffix, not a glob; `CLI::Path::Parallel` owns the glob
//!   form.

/// Build every entry whose last component matches the pattern, in order.
pub async fn Fn(Entry:Entry::PathEntryRow) {

	let Separator = Entry.Separator.to_string();

	let Pattern = Entry.Pattern;

	let Output = Entry.Output;

	Summary::Fn(
		futures::future::join_all(
			Entry
				.Entry
				.into_iter()
				.filter_map(|One| {
					match One.last() {
						Some(Last) => {
							match Last.ends_with(&Pattern) {
								true => Some(One.join(&Separator)),

								false => None,
							}
						},

						None => None,
					}
				})
				.map(|Each| {
					let Output = Output.clone();

					async move {
						match Build::Fn(&Each, Some(Output.as_str())).await {
							Ok(Built) => {
								match Built.is_empty() {
									true => {
										Err(format!(
											"Nothing built for {}",

											Each
										))
									},

									false => Ok((Each, format!("{:?}", Built))),
								}
							},

							Err(Cause) => {
								Err(format!(
									"Error generating summary for {}: {}",

									Each, Cause
								))
							},
						}
					}
				}),
		)
		.await
		.into_iter()
		.filter_map(|Each| {
			match Each {
				Ok(Built) => Some(Built),

				Err(Cause) => {
					eprintln!("{Cause}");

					None
				},
			}
		})
		.collect::<Vec<_>>(),
	);
}

use crate::{
	Build,
	CLI::Path::{Entry, Summary},
};
