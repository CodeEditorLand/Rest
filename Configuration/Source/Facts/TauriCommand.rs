//! # Facts::TauriCommand: `#[tauri::command]` functions as Tauri surfaces
//!
//! ## What this is
//!
//! Every `#[tauri::command]` function in a Rust source file, as a
//! `Store::Surface` row: plane `Tauri`, mechanism `tauri-command`, key the
//! function name, owner `Mountain`, provider `Native`, source `module:line`.
//!
//! ## Why it exists
//!
//! The Tauri command side of the IPC surface was a hand table
//! (`DispatchMatch`). Scanning the attribute gives the declared command list
//! directly, so the inventory joins the command name to its route and
//! provider row.
//!
//! ## What it refuses
//!
//! - A `#[tauri::command]` not followed by a `fn <name>`: no row.
//! - A `fn` without the attribute: no row.

/// Collect the `#[tauri::command]` functions from one Rust source string.
pub fn From(Text:&str, Relative:&str) -> Vec<Store::Surface::Type> {
	let mut Out:Vec<Store::Surface::Type> = Vec::new();

	let mut Pending = false;

	for (Index, Line) in Text.lines().enumerate() {
		let Trim = Line.trim();

		if Trim.starts_with("#[tauri::command") {
			Pending = true;

			continue;
		}

		if !Pending {
			continue;
		}

		let Position = R!(Let_Some(Trim.find("fn "), Position, {
			continue;
		}));

		let Rest = &Trim[Position + 3..];

		let Name:String = Rest
			.chars()
			.take_while(|Each| Each.is_alphanumeric() || *Each == '_')
			.collect();

		if Name.is_empty() {
			continue;
		}

		let Plane = String::from("Tauri");

		let Mechanism = String::from("tauri-command");

		Out.push(Store::Surface::Type {
			Id:Store::Surface::Id_Of(&Plane, &Mechanism, &Name, ""),

			Plane,

			Mechanism,

			Key:Name,

			Method:String::new(),

			Signature:String::new(),

			Owner:String::from("Mountain"),

			Provider:String::from("Native"),

			Source:format!("{Relative}:{}", Index + 1),

			Status:String::from("Derived"),

			Derivation:String::from("rust:tauri-command"),
		});

		Pending = false;
	}

	Out
}
