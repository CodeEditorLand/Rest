//! # Fact::Surface::TauriCommand: `#[tauri::command]` functions as Tauri surfaces
//!
//! ## Contract
//!
//! - `From(<Text>, <Relative>) -> Vec<Store::Inventory::Surface::Type>`: every
//!   `#[tauri::command]` function as a `Store::Inventory::Surface` row with
//!   plane `Tauri`, mechanism `tauri-command`, key the function name, owner
//!   `Mountain`, provider `Native` and source `<Relative>:<line>`.
//! - `MUST` record the line of the `fn ` declaration (mechanism: line index +
//!   1).
//! - Refuses a `fn` without a preceding `#[tauri::command]` attribute as a row
//!   (mechanism: `Pending` guard + `continue`).
//! - Refuses an attribute whose following `fn ` line yields no identifier
//!   characters as a row (mechanism: `Name.is_empty()` + `continue`).
//!
//! ## Limits
//!
//! - Line-based, not an AST: an attribute arms a pending match until the next
//!   line containing `fn `, so an unrelated function line between the attribute
//!   and its own function would be claimed.
//! - Does not filter test fixtures.
//! - Does not parse visibility, generics or parameters; `Signature` is empty.
//!
//! Because: the Tauri command side of the IPC surface was a hand table;
//! scanning the attribute gives the declared command list directly.

/// Collect the `#[tauri::command]` functions from one Rust source string.
pub fn From(
	Text: &str,

	Relative: &str,
) -> Vec<Store::Inventory::Surface::Type> {
	let mut Out: Vec<Store::Inventory::Surface::Type> = Vec::new();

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

		let Name: String = Rest
			.chars()
			.take_while(|Each| Each.is_alphanumeric() || *Each == '_')
			.collect();

		if Name.is_empty() {
			continue;
		}

		let Plane = String::from("Tauri");

		let Mechanism = String::from("tauri-command");

		Out.push(Store::Inventory::Surface::Type {
			Derivation: String::from("rust:tauri-command"),

			ID: Store::Inventory::Surface::ID_Of::Fn(
				&Plane, &Mechanism, &Name, "",
			),

			Key: Name,

			Mechanism,

			Method: String::new(),

			Owner: String::from("Mountain"),

			Plane,

			Provider: String::from("Native"),

			Signature: String::new(),

			Source: format!("{Relative}:{}", Index + 1),

			Status: String::from("Derived"),
		});

		Pending = false;
	}

	Out
}
