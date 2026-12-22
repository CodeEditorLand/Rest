//! # LibraryRest::Assembly: the Rest Element's Composite assembly
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly!`: declares Rest's materials, requires
//!   `filesystem` and provides `transform`.
//! - `MUST` keep every material's Operation inside its Division and every
//!   material name unique.
//! - Refuses an unnamed material, a duplicate key, or an operation outside its
//!   division (mechanism: `Compositional::Element_Assembly!` macro).
//!
//! ## Limits
//!
//! - It declares the assembly only; it does not implement the materials'
//!   operations.

Compositional::Element_Assembly! {
	Name: "Rest",

	Materials: [
		("Compiler", Notation, "Convert", "source", "output"),

		("Build", Fabrication, "Compile", "parts", "artifact"),

		("Bundle", Archive, "Store", "artifact", "bundle"),

		("Plan", Formation, "Resolve", "inputs", "plan"),

		("Rewrite", Notation, "Convert", "source", "source"),

		("Substitute", Notation, "Convert", "source", "source"),

		("Policy", Formation, "Constrain", "rule", "decision"),

		("Receipt", Notation, "Seal", "result", "receipt"),

		("Fact", Reason, "Extract", "source", "facts"),

		("Worker", Motion, "Schedule", "task", "result"),

		("Server", Exchange, "Deliver", "request", "response")
	],

	Requires: ["filesystem"],

	Provides: ["transform"],
}
