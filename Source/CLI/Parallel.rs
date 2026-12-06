//! # CLI::Parallel: the walk built concurrently
//!
//! ## What this is
//!
//! The concurrent order: entries are filtered by the glob pattern in
//! parallel, each match is built on its own task, and the results are
//! collected through one channel before the summary is printed.
//!
//! ## Why it exists
//!
//! The walk is cheap and the build is not, so the filter runs across the
//! pool while the builds run as tasks. One channel means the summary sees
//! every result, including the ones that finish out of order.
//!
//! ## What it refuses
//!
//! - An empty entry: a path with no components has no parent to build, so it is
//!   dropped before the join.
//! - A swallowed send failure: a result that cannot be delivered is reported on
//!   standard error.
//! - A second summary site: every branch ends in `CLI::Summary::Fn`.

use futures::stream::StreamExt;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::{
	Build,
	CLI::{Entry, Summary},
};

/// Build every entry whose joined path matches the pattern, concurrently.
pub async fn Fn(Entry:Entry::Struct) {
	let (Allow, mut Mark) = tokio::sync::mpsc::unbounded_channel();

	let Queue = futures::stream::FuturesUnordered::new();

	let Glob = globset::Glob::new(&Entry.Pattern)
		.expect("Invalid pattern")
		.compile_matcher();

	let Separator = Entry.Separator.to_string();

	for Each in Entry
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
		.collect::<Vec<String>>()
	{
		let Allow = Allow.clone();

		Queue.push(tokio::spawn(async move {
			match Build::Fn(&Each).await {
				Ok(Build) => {
					match Allow.send((Each, format!("{:?}", Build))) {
						Ok(()) => {},

						Err(Cause) => {
							eprintln!("Cannot Allow: {}", Cause);
						},
					}
				},

				Err(Cause) => {
					eprintln!("Cannot Build for {}: {}", Each, Cause)
				},
			}
		}));
	}

	tokio::spawn(async move {
		Queue.collect::<Vec<_>>().await;

		drop(Allow);
	});

	let mut Output = Vec::new();

	loop {
		match Mark.recv().await {
			Some((Each, Built)) => {
				Output.push((Each, Built));
			},

			None => {
				break;
			},
		}
	}

	Summary::Fn(Output);
}
