//! # Test::FactScanCache::Determinism: workers and cache state never reorder
//!
//! ## Contract
//!
//! - One worker, four workers, cold cache, warm cache and cache disabled all
//!   produce the same outcome snapshot byte for byte.
//! - `Stats.Threads` reports the configured pool size; a cold run reports
//!   `Parsed == FILES`, a warm run `Cached == FILES`.

use LibraryRest::Fact::Analysis::Kinds::Defaults;

use super::Support::{FILES, Populate, Scratch, Snapshot};

#[test]
pub fn Fn() {

	let Scratch = Scratch::New("determinism");

	Populate(&Scratch);

	let Kinds = Defaults::Fn();

	let Disabled = Scratch.Config(false);

	let Baseline = Snapshot(&Scratch.Run(&Kinds, &Disabled));

	// Single worker, cold cache, explicit local pool.
	let mut Single = Scratch.Config(true);

	Single.Threads = 1;

	Single.Directory = Scratch.Root.join("cache-single");

	let Single_Outcome = Scratch.Run(&Kinds, &Single);

	assert_eq!(Single_Outcome.Stats.Threads, 1);

	assert_eq!(Single_Outcome.Stats.Parsed, FILES);

	assert_eq!(Snapshot(&Single_Outcome), Baseline);

	// Four workers, cold cache, explicit local pool.
	let mut Quad = Scratch.Config(true);

	Quad.Threads = 4;

	Quad.Directory = Scratch.Root.join("cache-quad");

	let Quad_Outcome = Scratch.Run(&Kinds, &Quad);

	assert_eq!(Quad_Outcome.Stats.Threads, 4);

	assert_eq!(Snapshot(&Quad_Outcome), Baseline);

	// Warm with four workers: hits, still identical.
	let Quad_Warm = Scratch.Run(&Kinds, &Quad);

	assert_eq!(Quad_Warm.Stats.Cached, FILES);

	assert_eq!(Quad_Warm.Stats.Parsed, 0);

	assert_eq!(Snapshot(&Quad_Warm), Baseline);

	// Uncached with four workers: identical as well.
	let mut Uncached_Quad = Scratch.Config(false);

	Uncached_Quad.Threads = 4;

	let Uncached_Outcome = Scratch.Run(&Kinds, &Uncached_Quad);

	assert_eq!(Snapshot(&Uncached_Outcome), Baseline);

	// Two caches filled with different worker counts share no state and
	// produce identical outcomes.
	assert_eq!(
		Snapshot(&Single_Outcome),

		Snapshot(&Quad_Outcome),

		"worker count does not change the outcome"
	);
}
