//! # Rest::Assembly: the Rest Element's Composite assembly
//!
//! ## What this is
//!
//! The `Composite::Assembly` for Rest: the materials it implements and the
//! provider keys it requires and provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold Rest into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

Connective::Element_Assembly! {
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
