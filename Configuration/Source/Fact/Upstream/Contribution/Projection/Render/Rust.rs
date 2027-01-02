//! # Fact::Upstream::Contribution::Projection::Render::Rust: render the generated Rust contribution registry
//!
//! ## Contract
//!
//! - `Fn(&Model::Struct) -> String`: renders the deterministic Rust artifact
//!   with a provenance header, schema tag and digest; typed dispatch enums and
//!   rows, one shared string pool, packed command columns, a const
//!   `Build_Commands` builder, the lookup accessors, the keybinding rows and
//!   the classified contributes section rows.
//!
//! ## Limits
//!
//! - Pure text rendering through `quote!` and `Hosted::Code::Pretty`; no file
//!   or store access.

/// Render the generated Rust contribution registry.
pub fn Fn(Model: &Model::Struct) -> String {
	let Gateway_Count = Model
		.Commands
		.iter()
		.filter(|Each| {
			Each.Routed
				|| Each.Handler_Key == "Relay"
				|| !Each.Arguments.is_empty()
		})
		.count();

	let Schema_Literal = Rust_Literal::Fn(&Model.Schema);

	let Digest_Literal = Rust_Literal::Fn(&Model.Digest);

	let Source_Literal = Rust_Literal::Fn(Constant::Source_Path::Const);

	let Command_Count = Unsigned_Literal::Fn(Model.Commands.len());

	let Gateway_Count_Literal = Unsigned_Literal::Fn(Gateway_Count);

	let Menu_Count = Unsigned_Literal::Fn(Model.Menus.len());

	let Keybinding_Count = Unsigned_Literal::Fn(Model.Keybindings.len());

	let When_Clause_Count = Unsigned_Literal::Fn(Model.When_Clauses.len());

	let Configuration_Count = Unsigned_Literal::Fn(Model.Configurations.len());

	let View_Count = Unsigned_Literal::Fn(Model.Views.len());

	let Activation_Count = Unsigned_Literal::Fn(Model.Activations.len());

	let Section_Count = Unsigned_Literal::Fn(Model.Sections.len());

	let Source_Variants =
		["Route", "Extension", "ExtHostAPI", "Workbench", "Reference"];

	let Owner_Variants = ["StockRenderer", "Mountain", "ExtHost", "Disabled"];

	let Dispatch_Variants = [
		"Native",
		"Relay",
		"ForwardRenderer",
		"AwaitedRenderer",
		"ExtHostProxy",
		"Disabled",
		"Discard",
	];

	let Reply_Variants = ["None", "Reply"];

	let Source_Items: Vec<_> = Source_Variants
		.iter()
		.map(|Variant| Hosted::Code::Ident::Fn(Variant))
		.collect();

	let Source_Arms: Vec<_> = Source_Variants
		.iter()
		.map(|Variant| {
			let Ident = Hosted::Code::Ident::Fn(Variant);

			let Literal = Rust_Literal::Fn(Variant);

			quote! { Self::#Ident => #Literal, }
		})
		.collect();

	let Owner_Items: Vec<_> = Owner_Variants
		.iter()
		.map(|Variant| Hosted::Code::Ident::Fn(Variant))
		.collect();

	let Owner_Arms: Vec<_> = Owner_Variants
		.iter()
		.map(|Variant| {
			let Ident = Hosted::Code::Ident::Fn(Variant);

			let Literal = Rust_Literal::Fn(Variant);

			quote! { Self::#Ident => #Literal, }
		})
		.collect();

	let Dispatch_Items: Vec<_> = Dispatch_Variants
		.iter()
		.map(|Variant| Hosted::Code::Ident::Fn(Variant))
		.collect();

	let Dispatch_Arms: Vec<_> = Dispatch_Variants
		.iter()
		.map(|Variant| {
			let Ident = Hosted::Code::Ident::Fn(Variant);

			let Literal = Rust_Literal::Fn(Variant);

			quote! { Self::#Ident => #Literal, }
		})
		.collect();

	let Reply_Items: Vec<_> = Reply_Variants
		.iter()
		.map(|Variant| Hosted::Code::Ident::Fn(Variant))
		.collect();

	let Reply_Arms: Vec<_> = Reply_Variants
		.iter()
		.map(|Variant| {
			let Ident = Hosted::Code::Ident::Fn(Variant);

			let Literal = Rust_Literal::Fn(Variant);

			quote! { Self::#Ident => #Literal, }
		})
		.collect();

	let mut Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Derivations_Column: Vec<Vec<String>> = Vec::new();

	let mut Modules_Column: Vec<Vec<String>> = Vec::new();

	let mut Manifest_Owners_Column: Vec<Vec<String>> = Vec::new();

	let mut Enablement_Column: Vec<Vec<String>> = Vec::new();

	let mut Menus_Column: Vec<Vec<usize>> = Vec::new();

	let mut Keybindings_Column: Vec<Vec<usize>> = Vec::new();

	let mut Views_Column: Vec<Vec<usize>> = Vec::new();

	let mut Menu_Count_Column: Vec<usize> = Vec::new();

	let mut Keybinding_Count_Column: Vec<usize> = Vec::new();

	let mut Activation_Count_Column: Vec<usize> = Vec::new();

	let mut ID_Column: Vec<u16> = Vec::new();

	let mut Side_Column: Vec<u16> = Vec::new();

	let mut Handler_Key_Column: Vec<u16> = Vec::new();

	let mut Arguments_Column: Vec<u16> = Vec::new();

	let mut Routed_Column: Vec<u8> = Vec::new();

	let mut Capability_Column: Vec<u16> = Vec::new();

	let mut State_Column: Vec<u16> = Vec::new();

	let mut Reason_Column: Vec<u16> = Vec::new();

	let mut Source_Column = Vec::new();

	let mut Owner_Column = Vec::new();

	let mut Dispatch_Column = Vec::new();

	let mut Reply_Column = Vec::new();

	for Row in &Model.Commands {
		Derivations_Column.push(Row.Derivations.to_vec());

		Modules_Column.push(Row.Modules.to_vec());

		Manifest_Owners_Column.push(Row.Manifest_Owners.to_vec());

		Enablement_Column.push(Row.Enablement.to_vec());

		Menus_Column.push(Row.Menus.to_vec());

		Keybindings_Column.push(Row.Keybindings.to_vec());

		Views_Column.push(Row.Views.to_vec());

		Menu_Count_Column.push(Row.Menu_Count);

		Keybinding_Count_Column.push(Row.Keybinding_Count);

		Activation_Count_Column.push(Row.Activation_Count);

		ID_Column.push(Pool.Intern(&Row.ID));

		Side_Column.push(Pool.Intern(&Row.Side));

		Handler_Key_Column.push(Pool.Intern(&Row.Handler_Key));

		Arguments_Column.push(Pool.Intern(&Row.Arguments));

		Routed_Column.push(if Row.Routed { 1 } else { 0 });

		Capability_Column.push(Pool.Intern(&Row.Capability));

		State_Column.push(Pool.Intern(&Row.State));

		Reason_Column.push(Pool.Intern(&Row.Reason));

		Source_Column.push(Hosted::Code::Ident::Fn(&Row.Source));

		Owner_Column.push(Hosted::Code::Ident::Fn(&Row.Owner));

		Dispatch_Column.push(Hosted::Code::Ident::Fn(&Row.Dispatch));

		Reply_Column.push(Hosted::Code::Ident::Fn(&Row.Reply));
	}

	let Command_Source: Vec<_> = Source_Column
		.iter()
		.map(|Ident| quote! { ContributionCommandSource::#Ident })
		.collect();

	let Command_Owner: Vec<_> = Owner_Column
		.iter()
		.map(|Ident| quote! { ContributionCommandOwner::#Ident })
		.collect();

	let Command_Dispatch: Vec<_> = Dispatch_Column
		.iter()
		.map(|Ident| quote! { ContributionCommandDispatch::#Ident })
		.collect();

	let Command_Reply: Vec<_> = Reply_Column
		.iter()
		.map(|Ident| quote! { ContributionCommandReply::#Ident })
		.collect();

	let Command_Derivations: Vec<_> = Derivations_Column
		.iter()
		.map(|derivations| {
			let items: Vec<_> =
				derivations.iter().map(|d| quote! { #d }).collect();

			quote! { &[ #(#items),* ] }
		})
		.collect();

	let Command_Modules: Vec<_> = Modules_Column
		.iter()
		.map(|modules| {
			let items: Vec<_> = modules.iter().map(|m| quote! { #m }).collect();

			quote! { &[ #(#items),* ] }
		})
		.collect();

	let Command_Manifest_Owners: Vec<_> = Manifest_Owners_Column
		.iter()
		.map(|owners| {
			let items: Vec<_> = owners.iter().map(|o| quote! { #o }).collect();

			quote! { &[ #(#items),* ] }
		})
		.collect();

	let Command_Enablement: Vec<_> = Enablement_Column
		.iter()
		.map(|enablement| {
			let items: Vec<_> =
				enablement.iter().map(|e| quote! { #e }).collect();

			quote! { &[ #(#items),* ] }
		})
		.collect();

	let Command_Menus: Vec<_> = Menus_Column
		.iter()
		.map(|menus| {
			let items: Vec<_> = menus.iter().map(|m| quote! { #m }).collect();

			quote! { &[ #(#items),* ] }
		})
		.collect();

	let Command_Keybindings: Vec<_> = Keybindings_Column
		.iter()
		.map(|keybindings| {
			let items: Vec<_> =
				keybindings.iter().map(|k| quote! { #k }).collect();

			quote! { &[ #(#items),* ] }
		})
		.collect();

	let Command_Views: Vec<_> = Views_Column
		.iter()
		.map(|views| {
			let items: Vec<_> = views.iter().map(|v| quote! { #v }).collect();

			quote! { &[ #(#items),* ] }
		})
		.collect();

	let Command_Menu_Count: Vec<_> =
		Menu_Count_Column.iter().map(|count| quote! { #count }).collect();

	let Command_Keybinding_Count: Vec<_> =
		Keybinding_Count_Column.iter().map(|count| quote! { #count }).collect();

	let Command_Activation_Count: Vec<_> =
		Activation_Count_Column.iter().map(|count| quote! { #count }).collect();

	let Strings = Pool.Render_Strings("STRINGS");

	let Command_ID =
		Hosted::Code::Pool::Pool::Render_Column_u16("COMMAND_ID", &ID_Column);

	let Command_Side = Hosted::Code::Pool::Pool::Render_Column_u16(
		"COMMAND_SIDE",
		&Side_Column,
	);

	let Command_Handler_Key = Hosted::Code::Pool::Pool::Render_Column_u16(
		"COMMAND_HANDLER_KEY",
		&Handler_Key_Column,
	);

	let Command_Arguments = Hosted::Code::Pool::Pool::Render_Column_u16(
		"COMMAND_ARGUMENTS",
		&Arguments_Column,
	);

	let Command_Routed = Hosted::Code::Pool::Pool::Render_Column_u8(
		"COMMAND_ROUTED",
		&Routed_Column,
	);

	let Command_Capability = Hosted::Code::Pool::Pool::Render_Column_u16(
		"COMMAND_CAPABILITY",
		&Capability_Column,
	);

	let Command_State = Hosted::Code::Pool::Pool::Render_Column_u16(
		"COMMAND_STATE",
		&State_Column,
	);

	let Command_Reason = Hosted::Code::Pool::Pool::Render_Column_u16(
		"COMMAND_REASON",
		&Reason_Column,
	);

	let Text_Fn = Hosted::Code::Pool::Pool::Render_Text_Fn("Text");

	let Section_Rows:Vec<_> = Model
		.Sections
		.iter()
		.map(|Row| {
			let Name = Rust_Literal::Fn(&Row.Name);

			let Route = Rust_Literal::Fn(&Row.Route);

			let Extensions = Unsigned_Literal::Fn(Row.Extensions);

			let Count = Unsigned_Literal::Fn(Row.Count);

			let Entries = Unsigned_Literal::Fn(Row.Entries);

			quote! { ContributionSection { Name: #Name, Route: #Route, Extensions: #Extensions, Count: #Count, Entries: #Entries }, }
		})
		.collect();

	let Keybinding_Rows:Vec<_> = Model
		.Keybindings
		.iter()
		.map(|Row| {
			let Command = Rust_Literal::Fn(&Row.Command);

			let Key = Rust_Literal::Fn(&Row.Key);

			let When = Rust_Literal::Fn(&Row.When);

			let Platform = Rust_Literal::Fn(&Row.Platform);

			let Owner = Rust_Literal::Fn(&Row.Owner);

			quote! { ContributionKeybinding { Command: #Command, Key: #Key, When: #When, Platform: #Platform, Owner: #Owner }, }
		})
		.collect();

	let Tokens = quote! {
		/// Schema tag of the generated contribution registry.
		pub const CONTRIBUTION_SCHEMA:&str = #Schema_Literal;

		/// SHA-256 of the canonical typed contribution model.
		pub const CONTRIBUTION_DIGEST:&str = #Digest_Literal;

		/// Repository-relative path of the shared knowledge store whose typed rows the projection folds.
		pub const CONTRIBUTION_SOURCE:&str = #Source_Literal;

		/// Number of command dispatch rows in `CONTRIBUTION_COMMANDS`.
		pub const CONTRIBUTION_COMMAND_COUNT:usize = #Command_Count;

		/// Number of route-backed, relay or argument-bearing gateway rows in `CONTRIBUTION_COMMANDS`.
		pub const CONTRIBUTION_GATEWAY_COUNT:usize = #Gateway_Count_Literal;

		/// Number of menu items in `CONTRIBUTION_MENUS`.
		pub const CONTRIBUTION_MENU_COUNT:usize = #Menu_Count;

		/// Number of keybindings in `CONTRIBUTION_KEYBINDINGS`.
		pub const CONTRIBUTION_KEYBINDING_COUNT:usize = #Keybinding_Count;

		/// Number of unique when-clauses in `CONTRIBUTION_WHEN_CLAUSES`.
		pub const CONTRIBUTION_WHEN_CLAUSE_COUNT:usize = #When_Clause_Count;

		/// Number of configuration keys in `CONTRIBUTION_CONFIGURATIONS`.
		pub const CONTRIBUTION_CONFIGURATION_COUNT:usize = #Configuration_Count;

		/// Number of views in `CONTRIBUTION_VIEWS`.
		pub const CONTRIBUTION_VIEW_COUNT:usize = #View_Count;

		/// Number of activation events in `CONTRIBUTION_ACTIVATIONS`.
		pub const CONTRIBUTION_ACTIVATION_COUNT:usize = #Activation_Count;

		/// Source classification of one command dispatch row.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub enum ContributionCommandSource {
			#(#Source_Items),*
		}

		impl ContributionCommandSource {
			/// Stable string form of the value.
			pub fn As_Str(self) -> &'static str {
				match self {
					#(#Source_Arms)*
				}
			}
		}

		/// Execution owner of one command dispatch row.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub enum ContributionCommandOwner {
			#(#Owner_Items),*
		}

		impl ContributionCommandOwner {
			/// Stable string form of the owner.
			pub fn As_Str(self) -> &'static str {
				match self {
					#(#Owner_Arms)*
				}
			}
		}

		/// Dispatch class of one command row.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub enum ContributionCommandDispatch {
			#(#Dispatch_Items),*
		}

		impl ContributionCommandDispatch {
			/// Stable string form of the dispatch class.
			pub fn As_Str(self) -> &'static str {
				match self {
					#(#Dispatch_Arms)*
				}
			}
		}

		/// Whether the command returns a reply the caller awaits.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub enum ContributionCommandReply {
			#(#Reply_Items),*
		}

		impl ContributionCommandReply {
			/// Stable string form of the reply shape.
			pub fn As_Str(self) -> &'static str {
				match self {
					#(#Reply_Arms)*
				}
			}
		}

		/// One command dispatch row: the typed contract Mountain's command registration, execution fallback and argument validation read.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub struct ContributionCommand {
			pub ID:&'static str,

			pub Side:&'static str,

			pub Source:ContributionCommandSource,

			pub Owner:ContributionCommandOwner,

			pub Dispatch:ContributionCommandDispatch,

			pub Reply:ContributionCommandReply,

			pub Handler_Key:&'static str,

			pub Arguments:&'static str,

			pub Routed:bool,

			pub Capability:&'static str,

			pub State:&'static str,

			pub Reason:&'static str,

			pub Derivations:&'static [&'static str],

			pub Modules:&'static [&'static str],

			pub Manifest_Owners:&'static [&'static str],

			pub Enablement:&'static [&'static str],

			pub Menus:&'static [usize],

			pub Keybindings:&'static [usize],

			pub Views:&'static [usize],

			pub Menu_Count:usize,

			pub Keybinding_Count:usize,

			pub Activation_Count:usize,
		}

		/// Shared string pool for the command dispatch rows.
		#Strings

		#Command_ID
		#Command_Side
		#Command_Handler_Key
		#Command_Arguments
		#Command_Routed
		#Command_Capability
		#Command_State
		#Command_Reason

		/// Typed source column.
		const COMMAND_SOURCE:&[ContributionCommandSource] = &[ #(#Command_Source),* ];

		/// Typed owner column.
		const COMMAND_OWNER:&[ContributionCommandOwner] = &[ #(#Command_Owner),* ];

		/// Typed dispatch column.
		const COMMAND_DISPATCH:&[ContributionCommandDispatch] = &[ #(#Command_Dispatch),* ];

		/// Typed reply column.
		const COMMAND_REPLY:&[ContributionCommandReply] = &[ #(#Command_Reply),* ];

		/// Typed derivations column.
		const COMMAND_DERIVATIONS:&[&[&'static str]] = &[ #(#Command_Derivations),* ];

		/// Typed modules column.
		const COMMAND_MODULES:&[&[&'static str]] = &[ #(#Command_Modules),* ];

		/// Typed manifest owners column.
		const COMMAND_MANIFEST_OWNERS:&[&[&'static str]] = &[ #(#Command_Manifest_Owners),* ];

		/// Typed enablement column.
		const COMMAND_ENABLEMENT:&[&[&'static str]] = &[ #(#Command_Enablement),* ];

		/// Typed menus column.
		const COMMAND_MENUS:&[&[usize]] = &[ #(#Command_Menus),* ];

		/// Typed keybindings column.
		const COMMAND_KEYBINDINGS:&[&[usize]] = &[ #(#Command_Keybindings),* ];

		/// Typed views column.
		const COMMAND_VIEWS:&[&[usize]] = &[ #(#Command_Views),* ];

		/// Typed menu count column.
		const COMMAND_MENU_COUNT:&[usize] = &[ #(#Command_Menu_Count),* ];

		/// Typed keybinding count column.
		const COMMAND_KEYBINDING_COUNT:&[usize] = &[ #(#Command_Keybinding_Count),* ];

		/// Typed activation count column.
		const COMMAND_ACTIVATION_COUNT:&[usize] = &[ #(#Command_Activation_Count),* ];

		#Text_Fn

		const fn Build_Commands() -> [ContributionCommand; #Command_Count] {
			let mut Out:[ContributionCommand; #Command_Count] = [ContributionCommand {
				ID:"",

				Side:"unknown",

				Source:ContributionCommandSource::Reference,

				Owner:ContributionCommandOwner::StockRenderer,

				Dispatch:ContributionCommandDispatch::ForwardRenderer,

				Reply:ContributionCommandReply::None,

				Handler_Key:"",

				Arguments:"",

				Routed:false,

				Capability:"",

				State:"",

				Reason:"",

				Derivations:&[],

				Modules:&[],

				Manifest_Owners:&[],

				Enablement:&[],

				Menus:&[],

				Keybindings:&[],

				Views:&[],

				Menu_Count:0,

				Keybinding_Count:0,

				Activation_Count:0,
			}; #Command_Count];

			let mut Index = 0usize;

			while Index < #Command_Count {
				Out[Index] = ContributionCommand {
					ID:Text(STRINGS, COMMAND_ID, Index),

					Side:Text(STRINGS, COMMAND_SIDE, Index),

					Source:COMMAND_SOURCE[Index],

					Owner:COMMAND_OWNER[Index],

					Dispatch:COMMAND_DISPATCH[Index],

					Reply:COMMAND_REPLY[Index],

					Handler_Key:Text(STRINGS, COMMAND_HANDLER_KEY, Index),

					Arguments:Text(STRINGS, COMMAND_ARGUMENTS, Index),

					Routed:COMMAND_ROUTED[Index] != 0,

					Capability:Text(STRINGS, COMMAND_CAPABILITY, Index),

					State:Text(STRINGS, COMMAND_STATE, Index),

					Reason:Text(STRINGS, COMMAND_REASON, Index),

					Derivations:COMMAND_DERIVATIONS[Index],

					Modules:COMMAND_MODULES[Index],

					Manifest_Owners:COMMAND_MANIFEST_OWNERS[Index],

					Enablement:COMMAND_ENABLEMENT[Index],

					Menus:COMMAND_MENUS[Index],

					Keybindings:COMMAND_KEYBINDINGS[Index],

					Views:COMMAND_VIEWS[Index],

					Menu_Count:COMMAND_MENU_COUNT[Index],

					Keybinding_Count:COMMAND_KEYBINDING_COUNT[Index],

					Activation_Count:COMMAND_ACTIVATION_COUNT[Index],
				};

				Index += 1;
			}

			Out
		}

		/// Every unique command dispatch row sorted by ID: route, extension, ext-host API, workbench and reference commands from the typed store rows.
		pub const CONTRIBUTION_COMMANDS:&[ContributionCommand] = &Build_Commands();

		/// Find one command dispatch row by its ID (binary search over the sorted rows).
		pub fn Contribution_Command_Of(ID:&str) -> Option<&'static ContributionCommand> {
			CONTRIBUTION_COMMANDS.binary_search_by(|Each| Each.ID.cmp(ID)).ok().map(|Index| &CONTRIBUTION_COMMANDS[Index])
		}

		/// In-memory BBTreeMap view of the command dispatch rows keyed by command ID.
		pub fn Contribution_Gateway_Index() -> bbtree::unsync::BBTreeMap<&'static str, &'static ContributionCommand> {
			CONTRIBUTION_COMMANDS.iter().map(|Each| (Each.ID, Each)).collect()
		}

		/// Route-backed gateway descriptors a composition may register (not `Refused`).
		pub fn Contribution_Gateway_Routed() -> Vec<&'static ContributionCommand> {
			CONTRIBUTION_COMMANDS.iter().filter(|Each| Each.Routed && Each.State != "Refused").collect()
		}

		/// Workbench-internal command IDs whose dispatch is Relay and whose handler key is `Relay`.
		pub fn Contribution_Gateway_Relay_IDs() -> Vec<&'static str> {
			CONTRIBUTION_COMMANDS.iter().filter(|Each| Each.Dispatch == ContributionCommandDispatch::Relay && Each.Handler_Key == "Relay").map(|Each| Each.ID).collect()
		}

		/// Argument contract key validated before a native handler runs; empty when the command has no local contract.
		pub fn Contribution_Gateway_Arguments(ID:&str) -> &'static str {
			Contribution_Command_Of(ID).map(|Each| Each.Arguments).unwrap_or("")
		}

		/// Number of classified contributes sections in `CONTRIBUTION_SECTIONS`.
		pub const CONTRIBUTION_SECTION_COUNT:usize = #Section_Count;

		/// One classified contributes section aggregate row: upstream key, delivery route and declared/typed counts.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub struct ContributionSection {
			pub Name:&'static str,

			pub Route:&'static str,

			pub Extensions:usize,

			pub Count:usize,

			pub Entries:usize,
		}

		/// Every classified contributes section aggregate row sorted by key.
		pub const CONTRIBUTION_SECTIONS:&[ContributionSection] = &[ #(#Section_Rows),* ];

		/// One derived keybinding row: built-in extension manifest and source keybindings.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub struct ContributionKeybinding {
			pub Command:&'static str,

			pub Key:&'static str,

			pub When:&'static str,

			pub Platform:&'static str,

			pub Owner:&'static str,
		}

		/// Every derived keybinding row sorted by command, key, when, platform and owner.
		pub const CONTRIBUTION_KEYBINDINGS:&[ContributionKeybinding] = &[ #(#Keybinding_Rows),* ];
	};

	let Header_Text = Header::Fn("Rust", Model);

	let Body = Hosted::Code::Pretty::Fn(Tokens, &Header_Text);

	Body
}

use quote::quote;

use super::{Header, Rust_Literal, Unsigned_Literal};

use super::super::{Constant, Model};
