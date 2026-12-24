//! # Modules::Place: place every package in the closure of Names into Destination

/// Place every package in the closure of `Names` into `Destination`.
pub fn Fn(
	Names:&[String],

	Destination:&Path,

	Aliases:&[(String, String)],
) -> anyhow::Result<()> {
	let Roots = Roots();

	let mut Resolved:Vec<Package> = Vec::new();

	let mut Missing:Vec<String> = Vec::new();

	let mut Queue:Vec<String> = Names.to_vec();

	while let Some(Name) = Queue.pop() {
		if Resolved.iter().any(|Each| Each.Name == Name)
			|| Missing.contains(&Name)
		{
			continue;
		}

		let Directory = R!(Let_Some(
			Roots
				.iter()
				.map(|Root| Root.join(&Name))
				.find(|Directory| Directory.join("package.json").is_file()),
			Directory,
			{
				Missing.push(Name);

				continue;
			}
		));

		// The package's own runtime dependencies join the closure: a hoisted
		// install keeps them as siblings, so one level of walk reaches them.
		if let Ok(Raw) = std::fs::read_to_string(Directory.join("package.json"))
		{
			if let Ok(Parsed) = serde_json::from_str::<serde_json::Value>(&Raw)
			{
				if let Some(Map) =
					Parsed.get("dependencies").and_then(|Each| Each.as_object())
				{
					for Child in Map.keys() {
						if !Queue.contains(Child) {
							Queue.push(Child.clone());
						}
					}
				}
			}
		}

		Resolved.push(Package { Directory, Name });
	}

	let mut Placed = 0usize;

	let mut Failed = 0usize;

	for Each in &Resolved {
		let Alias = Aliases
			.iter()
			.find(|(Package, _)| Package == &Each.Name)
			.map(|(_, Alias)| Alias.clone())
			.unwrap_or_else(|| Each.Name.clone());

		let To = Destination.join(&Alias);

		match crate::Artifact::Operation::Fn::Fn(std::slice::from_ref(
			&crate::Artifact::Model::Candidate::Struct {
				Exclude:Exclusions(),

				Force:true,

				From:R!(Each.Directory |> Lossy),

				Recursive:true,

				To:R!(To |> Lossy),
			},
		)) {
			crate::Artifact::Model::Outcome::Enum::Published(_)
			| crate::Artifact::Model::Outcome::Enum::Unchanged(_) => {
				Placed += 1;
			},

			crate::Artifact::Model::Outcome::Enum::Missing
			| crate::Artifact::Model::Outcome::Enum::Conflict(_)
			| crate::Artifact::Model::Outcome::Enum::Refused(_) => {
				Failed += 1;

				println!(
					"modules\twarn: package {} did not place at {}",
					Each.Name,
					To.display()
				);
			},
		}
	}

	for Name in &Missing {
		println!(
			"modules\twarn: dependency {Name} is not installed in the \
			 workspace node_modules"
		);
	}

	println!(
		"modules\t{} package(s) placed at {}, {} missing, {} failed",
		Placed,
		Destination.display(),
		Missing.len(),
		Failed
	);

	Ok(())
}

use std::path::Path;

use super::Exclusions::Fn as Exclusions;
use super::Package::Struct as Package;
use super::Roots::Fn as Roots;
