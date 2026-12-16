//! # Model: Rest's own projections, assembled from plans
//!
//! ## What this is
//!
//! Rest declares its projections as `Model::Plan` values (columns + `{Field}`
//! templates) and the shared `Shared/Model` helper renders them from the
//! store's records. Today: `Services.md` and `Channels.md`.
//!
//! ## Why it exists
//!
//! The projection mechanism (render, digest, write, gate) is shared; the domain
//! knowledge (which columns, which fields) belongs to Rest and is declared here
//! as a plan, not hand-mapped row by row. The store is working state; git holds
//! text a reviewer can diff.
//!
//! ## What it refuses
//!
//! - An absent or unreadable store: reported by name, never projected as an
//!   empty table.
//! - A stale projection: `Model::Gate` refuses a committed file that no longer
//!   matches what the derivation renders.

use std::path::{Path, PathBuf};

const Services_Plan:Store::Model::Plan = Store::Model::Plan {
	Element:"Rest",

	Title:"Services",

	Destination:"",

	Selection:"",

	Columns:&[
		Store::Model::Column { Header:"Id", Template:"{Id}" },
		Store::Model::Column { Header:"Symbol", Template:"{Symbol}" },
		Store::Model::Column { Header:"Side", Template:"{Side}" },
		Store::Model::Column { Header:"Dependents", Template:"{Dependents}" },
		Store::Model::Column {
			Header:"Module:Line",

			Template:"{Module}:{Line}",
		},
	],
};

const Schemas_Plan:Store::Model::Plan = Store::Model::Plan {
	Element:"Rest",

	Title:"Schemas",

	Destination:"",

	Selection:"",

	Columns:&[
		Store::Model::Column { Header:"Id", Template:"{Id}" },
		Store::Model::Column { Header:"Kind", Template:"{Kind}" },
		Store::Model::Column { Header:"Side", Template:"{Side}" },
		Store::Model::Column {
			Header:"Module:Line",

			Template:"{Module}:{Line}",
		},
	],
};

const Commands_Plan:Store::Model::Plan = Store::Model::Plan {
	Element:"Rest",

	Title:"Commands",

	Destination:"",

	Selection:"",

	Columns:&[
		Store::Model::Column { Header:"Id", Template:"{Id}" },
		Store::Model::Column { Header:"Side", Template:"{Side}" },
		Store::Model::Column {
			Header:"Module:Line",

			Template:"{Module}:{Line}",
		},
	],
};

const Conditions_Plan:Store::Model::Plan = Store::Model::Plan {
	Element:"Rest",

	Title:"Conditions",

	Destination:"",

	Selection:"",

	Columns:&[
		Store::Model::Column { Header:"Kind", Template:"{Kind}" },
		Store::Model::Column { Header:"Expression", Template:"{Expression}" },
		Store::Model::Column {
			Header:"Module:Line",

			Template:"{Module}:{Line}",
		},
	],
};

const Proxies_Plan:Store::Model::Plan = Store::Model::Plan {
	Element:"Rest",

	Title:"Proxies",

	Destination:"",

	Selection:"",

	Columns:&[
		Store::Model::Column { Header:"Id", Template:"{Id}" },
		Store::Model::Column { Header:"Interface", Template:"{Interface}" },
		Store::Model::Column { Header:"Side", Template:"{Side}" },
		Store::Model::Column {
			Header:"Module:Line",

			Template:"{Module}:{Line}",
		},
	],
};

const Channels_Plan:Store::Model::Plan = Store::Model::Plan {
	Element:"Rest",

	Title:"Channels",

	Destination:"",

	Selection:"",

	Columns:&[
		Store::Model::Column { Header:"Id", Template:"{Id}" },
		Store::Model::Column { Header:"Service", Template:"{Service}" },
		Store::Model::Column { Header:"Side", Template:"{Side}" },
		Store::Model::Column {
			Header:"Module:Line",

			Template:"{Module}:{Line}",
		},
	],
};

/// The services projection, as text.
pub fn Services(Store:&Path, Revision:&str) -> Result<String, String> {
	let Rows = Values(&Store::Service::Read(Store)?)?;

	Ok(Store::Model::Table(&Services_Plan, Revision, &Rows))
}

/// The schemas projection, as text.
pub fn Schemas(Store:&Path, Revision:&str) -> Result<String, String> {
	let Rows = Values(&Store::Schema::Read(Store)?)?;

	Ok(Store::Model::Table(&Schemas_Plan, Revision, &Rows))
}

/// The commands projection, as text.
pub fn Commands(Store:&Path, Revision:&str) -> Result<String, String> {
	let Rows = Values(&Store::Command::Read(Store)?)?;

	Ok(Store::Model::Table(&Commands_Plan, Revision, &Rows))
}

/// The conditions projection, as text.
pub fn Conditions(Store:&Path, Revision:&str) -> Result<String, String> {
	let Rows = Values(&Store::Condition::Read(Store)?)?;

	Ok(Store::Model::Table(&Conditions_Plan, Revision, &Rows))
}

/// The proxies projection, as text.
pub fn Proxies(Store:&Path, Revision:&str) -> Result<String, String> {
	let Rows = Values(&Store::Proxy::Read(Store)?)?;

	Ok(Store::Model::Table(&Proxies_Plan, Revision, &Rows))
}

/// The channels projection, as text.
pub fn Channels(Store:&Path, Revision:&str) -> Result<String, String> {
	let Rows = Values(&Store::Channel::Read(Store)?)?;

	Ok(Store::Model::Table(&Channels_Plan, Revision, &Rows))
}

/// Render and write `Model/Services.md`, `Model/Channels.md`,
/// `Model/Requirements.md` beside Rest's source, and record the requirements
/// the plans generated.
pub fn Emit(
	Store:&Path,

	ElementDir:&Path,

	Revision:&str,
) -> Result<Vec<PathBuf>, String> {
	let mut Out = Vec::new();

	let Services = Services(Store, Revision)?;

	Out.push(Store::Model::Write(ElementDir, "Services.md", &Services)?);

	let Channels = Channels(Store, Revision)?;

	Out.push(Store::Model::Write(ElementDir, "Channels.md", &Channels)?);

	let Schemas = Schemas(Store, Revision)?;

	Out.push(Store::Model::Write(ElementDir, "Schemas.md", &Schemas)?);

	let Proxies = Proxies(Store, Revision)?;

	Out.push(Store::Model::Write(ElementDir, "Proxies.md", &Proxies)?);

	let Conditions = Conditions(Store, Revision)?;

	Out.push(Store::Model::Write(ElementDir, "Conditions.md", &Conditions)?);

	let Commands = Commands(Store, Revision)?;

	Out.push(Store::Model::Write(ElementDir, "Commands.md", &Commands)?);

	// The plans generated these factors; they also generate what must hold of
	// them.
	let Requirements = vec![
		Store::Model::Check(
			"Rest",
			"Services",
			"Services.md",
			ElementDir,
			Revision,
			&Services,
		),
		Store::Model::Check(
			"Rest",
			"Channels",
			"Channels.md",
			ElementDir,
			Revision,
			&Channels,
		),
		Store::Model::Check(
			"Rest",
			"Schemas",
			"Schemas.md",
			ElementDir,
			Revision,
			&Schemas,
		),
		Store::Model::Check(
			"Rest",
			"Proxies",
			"Proxies.md",
			ElementDir,
			Revision,
			&Proxies,
		),
		Store::Model::Check(
			"Rest",
			"Conditions",
			"Conditions.md",
			ElementDir,
			Revision,
			&Conditions,
		),
		Store::Model::Check(
			"Rest",
			"Commands",
			"Commands.md",
			ElementDir,
			Revision,
			&Commands,
		),
	];

	Store::Requirement::Write_With(
		Store,
		&Requirements,
		"rest:model",
		"requirements",
	)?;

	let Requirements_Text =
		Store::Model::Requirements("Rest", Revision, &Requirements);

	Out.push(Store::Model::Write(
		ElementDir,
		"Requirements.md",
		&Requirements_Text,
	)?);

	// The journal entry for this run: what ran, on which revision, with every
	// output.
	let Output = format!(
		"Services.md={};Channels.md={};Schemas.md={};Proxies.md={};Conditions.\
		 md={};Commands.md={};Requirements.md={}",
		Store::Model::Digest_Of(&Services),
		Store::Model::Digest_Of(&Channels),
		Store::Model::Digest_Of(&Schemas),
		Store::Model::Digest_Of(&Proxies),
		Store::Model::Digest_Of(&Conditions),
		Store::Model::Digest_Of(&Commands),
		Store::Model::Digest_Of(&Requirements_Text),
	);

	let Run = Receipt(Revision, &Output);

	Store::Receipt::Write_With(
		Store,
		&[Run.clone()],
		"rest:model",
		"receipts",
	)?;

	Out.push(Store::Model::Write(
		ElementDir,
		"Receipts.md",
		&Store::Model::Receipts("Rest", Revision, &[Run]),
	)?);

	Ok(Out)
}

/// The receipt for one Rest model run: `Output` is the canonical `file=sha256`
/// list of every projection the run wrote; the receipt stores its digest.
pub fn Receipt(Revision:&str, Output:&str) -> Store::Receipt::Type {
	let Digest = Store::Model::Digest_Of(Output);

	let Short:String = Digest.chars().take(12).collect();

	Store::Receipt::Type {
		Element:String::from("Rest"),

		Id:format!("{Revision}:{Short}"),

		Rule:String::from("rest:model:emit"),

		Revision:Revision.to_string(),

		Output:Digest,

		Gate:String::from("Rest/Test/Model"),

		Verdict:String::from("projected"),
	}
}

/// Record values for the plan's field templates.
fn Values<Each:serde::Serialize>(
	Rows:&[Each],
) -> Result<Vec<serde_json::Value>, String> {
	Rows.iter()
		.map(|One| {
			(serde_json::to_value(One)).map_err(|Each| format!("{Each}"))
		})
		.collect()
}
