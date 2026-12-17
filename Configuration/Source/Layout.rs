//! # Layout: the path facts one run of this compiler reads and writes
//!
//! ## What this is
//!
//! The five paths a run rests on, as one value: the two trees it reads from and
//! writes to, and the three directory names it reaches inside them.
//!
//! ## Why it exists
//!
//! They were five separate constants, and before that they were private
//! constants copied into `Extensions`, `Server` and `Artifact::Server` -
//! `../Rest/Target/Microsoft/VSCode` spelled four times, the dependency path
//! twice, `extensions` a bare literal in four places across two layouts.
//! `Reach` held a fifth spelling of the target tree with `/out` already
//! appended.
//!
//! One value rather than five constants, because a layout is one fact: a run
//! that took the target tree from one place and `out` from another would be
//! describing a tree that does not exist. A struct cannot be half-supplied.
//!
//! It is a value and not a constant so that the compiler is reusable: another
//! Element compiles a different tree, and `Layout::Default::Fn` is only Rest's
//! own answer. A caller constructs its own and passes it down.
//!
//! ## What it refuses
//!
//! - A derived path: the fields are the facts, not the compositions. A caller
//!   that needs `out/vs` joins `Out` onto `Target` itself, so no module can
//!   invent a position that `Layout` does not name.
//! - An absolute path: every field stays relative to the run's working
//!   directory, so nothing here outlives the run that resolved it. `Test/` runs
//!   from the crate root and a build runs from `Element/Output`; a caller that
//!   needs an absolute path resolves one at the point it knows the directory.
//! - A second spelling: there is one value per run, threaded, so no module can
//!   invent a tree the caller did not supply.
//!
//! ## Schema index
//!
//! `Layout` holds the value and declares one child, `Default`, which supplies
//! Rest's own product paths.

pub mod Default;

pub mod Land;

/// The path facts one run rests on.
pub struct Struct {
	/// The tree the run reads: upstream's editor checkout.
	pub Dependency:&'static str,

	/// The tree the run writes: the product it hands on.
	pub Target:&'static str,

	/// The directory a tree keeps its TypeScript in.
	pub Source:&'static str,

	/// The directory a tree keeps its compiled modules in.
	pub Out:&'static str,

	/// The directory an extension tree keeps its members in.
	pub Extension:&'static str,
}
