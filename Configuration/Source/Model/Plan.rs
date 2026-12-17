//! # Model::Plan: Rest's projection declarations and their renders
//!
//! ## What this is
//!
//! The six projection plans Rest declares - columns and `{Field}` templates for
//! `Services`, `Schemas`, `Commands`, `Conditions`, `Proxies` and `Channels` -
//! and one render function per plan over the store's rows.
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
//! - A row mapped by hand: every row goes through `Values`, and the shared
//!   `Store::Model::Fill` renders a missing or null field as `-` rather than
//!   failing the render (verified in `Shared/Store/Source/Model.rs`).

use std::path::Path;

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

const Extensions_Plan:Store::Model::Plan = Store::Model::Plan {
	Element:"Rest",

	Title:"Extensions",

	Destination:"",

	Selection:"",

	Columns:&[
		Store::Model::Column { Header:"Id", Template:"{Id}" },
		Store::Model::Column { Header:"Directory", Template:"{Directory}" },
		Store::Model::Column { Header:"Version", Template:"{Version}" },
		Store::Model::Column { Header:"Main", Template:"{Main}" },
		Store::Model::Column { Header:"Browser", Template:"{Browser}" },
		Store::Model::Column {
			Header:"Dependencies",

			Template:"{Dependencies}",
		},
	],
};

/// The extensions projection, as text.
pub fn Extensions(Store:&Path, Revision:&str) -> Result<String, String> {
	let Rows = Values(&Store::Extension::Read(Store)?)?;

	Ok(Store::Model::Table(&Extensions_Plan, Revision, &Rows))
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
