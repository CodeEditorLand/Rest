//! # Rest::Assembly: the Rest Element's Materia assembly
//!
//! ## What this is
//!
//! The `Materia::Assembly` for Rest: the materials it implements and the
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

use Backplane::Backplane as Graph_Type;
use Materia::{Assembly as Declaration_Type, Catalogue::Division, Material};

/// The materials Rest implements.
pub fn Materials() -> Vec<Material> {
	vec![
		Material::New(
			"Compiler",
			Division::Notation,
			"Convert",
			"source",
			"output",
		),
		Material::New(
			"Build",
			Division::Fabrication,
			"Compile",
			"parts",
			"artifact",
		),
		Material::New(
			"Bundle",
			Division::Archive,
			"Store",
			"artifact",
			"bundle",
		),
		Material::New("Plan", Division::Formation, "Resolve", "inputs", "plan"),
		Material::New(
			"Rewrite",
			Division::Notation,
			"Convert",
			"source",
			"source",
		),
		Material::New(
			"Substitute",
			Division::Notation,
			"Convert",
			"source",
			"source",
		),
		Material::New(
			"Policy",
			Division::Formation,
			"Constrain",
			"rule",
			"decision",
		),
		Material::New(
			"Receipt",
			Division::Notation,
			"Seal",
			"result",
			"receipt",
		),
		Material::New("Facts", Division::Reason, "Extract", "source", "facts"),
		Material::New("Worker", Division::Motion, "Schedule", "task", "result"),
		Material::New(
			"Server",
			Division::Exchange,
			"Deliver",
			"request",
			"response",
		),
	]
}

/// The Division/Operation address of each material Rest implements.
pub fn Addresses() -> Vec<String> { Materia::Addresses(&Materials()) }

/// Rest's assembly over its materials.
pub fn Declaration() -> Declaration_Type {
	Declaration_Type::From_Materials(
		"Rest",
		&Materials(),
		&["filesystem"],
		&["transform"],
	)
}

/// Fold Rest's assembly into a backplane graph.
pub fn Graph() -> Result<Graph_Type, String> {
	let Declaration = Declaration();

	let Out = Backplane::Assembly_Graph(
		&Declaration.Name,
		&Declaration.Materials,
		&Declaration.Requires,
		&Declaration.Provides,
	)
	.map_err(|Why| Why.Text())?;

	Out.Validate()?;

	Ok(Out)
}
