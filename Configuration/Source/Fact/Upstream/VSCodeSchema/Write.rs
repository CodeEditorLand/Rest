//! # Fact::Upstream::VSCodeSchema::Write: publish the derived VS Code facts as typed store rows
//!
//! ## Contract
//!
//! - `Publish(<Store>, <Model>, <Protocol>, <Inventory>, <Dts>, <API>, <Types>,
//!   <Proxies>) -> Result<usize, String>`: converts every derived VS Code
//!   side-pass fact into its typed `Store::Upstream::VSCode*` rows, replaces
//!   the tables in `Target/Knowledge.redb` and returns the number of rows
//!   published. No JSON fact file is written.
//! - `Emit_Mountain(<API>, <Dts>) -> Result<(), String>`: renders the typed
//!   compile-time Rust projection of the `vscode-api` rows and the
//!   `vscode.d.ts` inventory/surface pairs into
//!   `Element/Mountain/Configuration/Generated/Fact/{VSCodeAPI,VSCodeDts}.rs`
//!   through `Hosted::File::WriteChangedAtomic`.
//! - `MUST` refuse a duplicate protocol method or schema method key naming the
//!   key.
//!
//! ## Limits
//!
//! - Mapping and projection only; the derivation stays in `Fn`.
//! - The Mountain projection is rendered from the typed rows, never from a JSON
//!   document.

/// Relative path of the generated Mountain API projection.
pub(super) const Mountain_API_Path:&str =
	"../Mountain/Configuration/Generated/Fact/VSCodeAPI.rs";

/// Relative path of the generated Mountain d.ts projection.
pub(super) const Mountain_Dts_Path:&str =
	"../Mountain/Configuration/Generated/Fact/VSCodeDts.rs";

/// Publish every derived VS Code fact as typed store rows.
///
/// # Errors
///
/// Returns a message when a row key repeats or a typed table cannot be
/// written.
pub(super) fn Publish(
	Store_Path:&Path,

	Model:&crate::Schema::Shape::Model::Struct,

	Protocol:&crate::Schema::Protocol::Struct,

	Inventory:&crate::Schema::Inventory::Protocol::Struct,

	Dts:&crate::Schema::Inventory::Dts::Struct,

	API:&[Store::Inventory::Surface::Type],

	Types:&[Store::Contract::Schema::Type],

	Proxies:&[Store::Contract::Proxy::Type],
) -> Result<usize, String> {
	let mut Count = 0usize;

	// --- protocol --------------------------------------------------------
	let Channels:Vec<Store::Upstream::VSCodeProtocolChannel::Type> = Protocol
		.Channels
		.iter()
		.map(|(Name, Channel)| {
			Store::Upstream::VSCodeProtocolChannel::Type {
				Name:Name.clone(),

				ContextKey:Channel.Context_Key.clone(),

				Shape:Channel.Shape.clone(),

				Methods:Channel
					.Methods
					.iter()
					.map(|(Method, _)| Method.clone())
					.collect(),
			}
		})
		.collect();

	Count += Channels.len();

	Store::Upstream::VSCodeProtocolChannel::Write(Store_Path, &Channels)?;

	let Shapes:Vec<Store::Upstream::VSCodeProtocolShape::Type> = Protocol
		.Shapes
		.iter()
		.map(|(Name, Shape)| {
			let Methods = match Inventory.Shape_Methods.get(Name) {
				Some(Order) if !Order.is_empty() => Order.clone(),

				_ => {
					Shape
						.Methods
						.iter()
						.map(|(Method, _)| Method.clone())
						.collect()
				},
			};

			Store::Upstream::VSCodeProtocolShape::Type {
				Name:Name.clone(),

				Methods,
			}
		})
		.collect();

	Count += Shapes.len();

	Store::Upstream::VSCodeProtocolShape::Write(Store_Path, &Shapes)?;

	let mut Methods:BTreeMap<
		String,
		Store::Upstream::VSCodeProtocolMethod::Type,
	> = BTreeMap::new();

	for (Shape_Name, Shape) in Protocol.Shapes.iter() {
		for (Method_Name, Signature) in Shape.Methods.iter() {
			let Row = Store::Upstream::VSCodeProtocolMethod::Type {
				Owner:Shape_Name.clone(),

				OwnerKind:String::from("Shape"),

				Method:Method_Name.clone(),

				Channel:Signature.Channel.clone(),

				Params:Signature
					.Params
					.iter()
					.map(|Param| {
						Store::Upstream::VSCodeProtocolMethod::VSCodeProtocolParam {
							Name:Param.Name.clone(),

							Type:Param.Type.clone(),

							Optional:Param.Optional,

							Rest:Param.Rest,
						}
					})
					.collect(),

				ParamTypes:Signature.Param_Types.iter().cloned().collect(),

				Return:Signature.Return.clone(),

				ReturnNames:Signature.Return_Names.iter().cloned().collect(),

				ReturnOptionalThenable:Signature.Return_Optional_Thenable,

				ReturnVoid:Signature.Return_Void,

				TypeParams:Signature.Type_Params.clone(),

				Event:Signature.Event,

				Register:Signature.Register,
			};

			let Key = format!("Shape@{Shape_Name}@{Method_Name}");

			if Methods.insert(Key.clone(), Row).is_some() {
				return Err(format!(
					"vscode protocol method key {Key} repeats"
				));
			}
		}
	}

	let Methods:Vec<Store::Upstream::VSCodeProtocolMethod::Type> =
		Methods.into_values().collect();

	Count += Methods.len();

	Store::Upstream::VSCodeProtocolMethod::Write(Store_Path, &Methods)?;

	let Aliases:Vec<Store::Upstream::VSCodeProtocolAlias::Type> = Protocol
		.Aliases
		.iter()
		.map(|(Key, Value)| {
			Store::Upstream::VSCodeProtocolAlias::Type {
				Key:Key.clone(),

				Value:Value.clone(),
			}
		})
		.collect();

	Count += Aliases.len();

	Store::Upstream::VSCodeProtocolAlias::Write(Store_Path, &Aliases)?;

	let Proxy_Order:Vec<Store::Upstream::VSCodeProtocolProxyOrder::Type> =
		Protocol
			.Proxy_Order
			.iter()
			.enumerate()
			.map(|(Index, Name)| {
				Store::Upstream::VSCodeProtocolProxyOrder::Type {
					Index:Index as u32,

					Name:Name.clone(),
				}
			})
			.collect();

	Count += Proxy_Order.len();

	Store::Upstream::VSCodeProtocolProxyOrder::Write(Store_Path, &Proxy_Order)?;

	let Proxy_Rows:Vec<Store::Upstream::VSCodeProtocolProxy::Type> = Proxies
		.iter()
		.map(|Each| {
			Store::Upstream::VSCodeProtocolProxy::Type {
				ID:Each.ID.clone(),

				Interface:Each.Interface.clone(),

				Module:Each.Module.clone(),

				Line:Each.Line,

				SourceSHA256:Each.SourceSHA256.clone(),

				Side:Each.Side.clone(),

				Derivation:Each.Derivation.clone(),
			}
		})
		.collect();

	Count += Proxy_Rows.len();

	Store::Upstream::VSCodeProtocolProxy::Write(Store_Path, &Proxy_Rows)?;

	let Inventory_Row = Store::Upstream::VSCodeProtocolInventory::Type {
		Key:String::from("protocol"),

		Shapes:Inventory.Shapes,

		ShapeNames:Inventory.Shape_Names.clone(),

		ShapeMethods:Inventory
			.Shape_Methods
			.iter()
			.map(|(Name, Methods)| (Name.clone(), Methods.clone()))
			.collect(),

		DollarMethods:Inventory.Dollar_Methods,

		RegisterMethods:Inventory.Register_Methods,

		ProxyIdentifiers:Inventory.Proxy_Identifiers,
	};

	Count += 1;

	Store::Upstream::VSCodeProtocolInventory::Write(
		Store_Path,
		&[Inventory_Row],
	)?;

	// --- language-feature schema ----------------------------------------
	let Interfaces:Vec<Store::Upstream::VSCodeSchemaInterface::Type> = Model
		.Interfaces
		.iter()
		.map(|Interface| {
			Store::Upstream::VSCodeSchemaInterface::Type {
				Name:Interface.Name.clone(),

				Fields:Interface
					.Fields
					.iter()
					.map(|Field| {
						Store::Upstream::VSCodeSchemaInterface::VSCodeSchemaField {
						Name:Field.Name.clone(),

						Type:Field.Type.clone(),

						Readonly:Field.Readonly,
					}
					})
					.collect(),

				Methods:Interface
					.Methods
					.iter()
					.map(|Method| Method.Name.clone())
					.collect(),
			}
		})
		.collect();

	Count += Interfaces.len();

	Store::Upstream::VSCodeSchemaInterface::Write(Store_Path, &Interfaces)?;

	let mut Schema_Methods:BTreeMap<
		String,
		Store::Upstream::VSCodeSchemaMethod::Type,
	> = BTreeMap::new();

	let mut Push_Method = |Method:&crate::Schema::Shape::Method::Struct,

	                       Schema_Methods:&mut BTreeMap<
		String,
		Store::Upstream::VSCodeSchemaMethod::Type,
	>|
	 -> Result<(), String> {
		let Key = format!("{}@{}", Method.Namespace, Method.Name);

		if Schema_Methods
			.insert(
				Key.clone(),
				Store::Upstream::VSCodeSchemaMethod::Type {
					Owner:Method.Namespace.clone(),

					Name:Method.Name.clone(),

					Params:Method
						.Params
						.iter()
						.map(|Param| {
							Store::Upstream::VSCodeSchemaMethod::VSCodeSchemaParam {
						Name:Param.Name.clone(),

						Type:Param.Type.clone(),

						Optional:Param.Optional,

						Rest:Param.Rest,
					}
						})
						.collect(),

					Return:Method.Return.clone(),

					Signature:Method.Signature.clone(),

					Targets:Method.Target.clone(),
				},
			)
			.is_some()
		{
			return Err(format!("vscode schema method key {Key} repeats"));
		}

		Ok(())
	};

	for Method in &Model.Methods {
		Push_Method(Method, &mut Schema_Methods)?;
	}

	for Interface in &Model.Interfaces {
		for Method in &Interface.Methods {
			Push_Method(Method, &mut Schema_Methods)?;
		}
	}

	let Schema_Methods:Vec<Store::Upstream::VSCodeSchemaMethod::Type> =
		Schema_Methods.into_values().collect();

	Count += Schema_Methods.len();

	Store::Upstream::VSCodeSchemaMethod::Write(Store_Path, &Schema_Methods)?;

	let API_Rows:Vec<Store::Upstream::VSCodeSchemaAPI::Type> = Model
		.API
		.iter()
		.enumerate()
		.map(|(Index, Entry)| {
			Store::Upstream::VSCodeSchemaAPI::Type {
				Index:Index as u32,

				Namespace:Entry.Namespace.clone(),

				Name:Entry.Name.clone(),

				Params:Entry
					.Params
					.iter()
					.map(|Param| {
						Store::Upstream::VSCodeSchemaAPI::VSCodeSchemaAPIParam {
							Name:Param.Name.clone(),

							Type:Param.Type.clone(),

							Optional:Param.Optional,
						}
					})
					.collect(),

				Returns:Entry.Returns.clone(),
			}
		})
		.collect();

	Count += API_Rows.len();

	Store::Upstream::VSCodeSchemaAPI::Write(Store_Path, &API_Rows)?;

	let mut Schema_Types:Vec<Store::Upstream::VSCodeSchemaType::Type> =
		Vec::new();

	for (Kind, Names) in [
		("interfaces", &Model.Types.Interfaces),
		("classes", &Model.Types.Classes),
		("enums", &Model.Types.Enums),
		("aliases", &Model.Types.Aliases),
		("events", &Model.Types.Events),
		("namespaces", &Model.Types.Namespaces),
		("variables", &Model.Types.Variables),
		("functions", &Model.Types.Functions),
	] {
		for Name in Names {
			Schema_Types.push(Store::Upstream::VSCodeSchemaType::Type {
				Index:Schema_Types.len() as u32,

				Kind:Kind.to_string(),

				Name:Name.clone(),
			});
		}
	}

	Count += Schema_Types.len();

	Store::Upstream::VSCodeSchemaType::Write(Store_Path, &Schema_Types)?;

	let Schema_Meta = Store::Upstream::VSCodeSchemaMeta::Type {
		Key:String::from("schema"),

		Interfaces:Model.Interfaces.len(),

		Methods:Schema_Methods.len(),

		API:Model.API.len(),

		Types:Schema_Types.len(),
	};

	Count += 1;

	Store::Upstream::VSCodeSchemaMeta::Write(Store_Path, &[Schema_Meta])?;

	// --- declared types, API signature rows and d.ts inventory -----------
	let Type_Rows:Vec<Store::Upstream::VSCodeType::Type> = Types
		.iter()
		.map(|Each| {
			Store::Upstream::VSCodeType::Type {
				ID:Each.ID.clone(),

				Kind:Each.Kind.clone(),

				Name:Each.Name.clone(),

				Module:Each.Module.clone(),

				Line:Each.Line,

				SourceSHA256:Each.SourceSHA256.clone(),

				Side:Each.Side.clone(),

				Extends:Each.Extends.clone(),

				Members:Each
					.Members
					.iter()
					.map(|Member| {
						Store::Upstream::VSCodeType::VSCodeTypeMember {
							Name:Member.Name.clone(),

							Kind:Member.Kind.clone(),

							Signature:Member.Signature.clone(),
						}
					})
					.collect(),

				Holes:Each
					.Holes
					.iter()
					.map(|Hole| {
						Store::Upstream::VSCodeType::VSCodeTypeHole {
							Expected:Hole.Expected.clone(),

							Text:Hole.Text.clone(),
						}
					})
					.collect(),

				Derivation:Each.Derivation.clone(),
			}
		})
		.collect();

	Count += Type_Rows.len();

	Store::Upstream::VSCodeType::Write(Store_Path, &Type_Rows)?;

	let Signature_Rows:Vec<Store::Upstream::VSCodeAPI::Type> = API
		.iter()
		.map(|Each| {
			Store::Upstream::VSCodeAPI::Type {
				ID:Each.ID.clone(),

				Plane:Each.Plane.clone(),

				Mechanism:Each.Mechanism.clone(),

				Key:Each.Key.clone(),

				Method:Each.Method.clone(),

				Signature:Each.Signature.clone(),

				Owner:Each.Owner.clone(),

				Provider:Each.Provider.clone(),

				Source:Each.Source.clone(),

				Status:Each.Status.clone(),

				Derivation:Each.Derivation.clone(),
			}
		})
		.collect();

	Count += Signature_Rows.len();

	Store::Upstream::VSCodeAPI::Write(Store_Path, &Signature_Rows)?;

	let Dts_Row = Store::Upstream::VSCodeDTS::Type {
		Key:String::from("vscode-dts"),

		Namespaces:Dts.Namespaces,

		Declarations:Dts.Declarations,

		Members:Dts.Members,
	};

	Count += 1;

	Store::Upstream::VSCodeDTS::Write(Store_Path, &[Dts_Row])?;

	let Surface_Rows:Vec<Store::Upstream::VSCodeDTSSurface::Type> = Dts
		.Surface
		.iter()
		.enumerate()
		.map(|(Index, (Namespace, Name))| {
			Store::Upstream::VSCodeDTSSurface::Type {
				Index:Index as u32,

				Namespace:Namespace.clone(),

				Name:Name.clone(),
			}
		})
		.collect();

	Count += Surface_Rows.len();

	Store::Upstream::VSCodeDTSSurface::Write(Store_Path, &Surface_Rows)?;

	Emit_Mountain(&Signature_Rows, Dts)?;

	Ok(Count)
}

/// Escape one Rust string literal.
fn Literal(Text:&str) -> String {
	let mut Out = String::with_capacity(Text.len() + 2);

	Out.push('"');

	for Character in Text.chars() {
		match Character {
			'\\' => Out.push_str("\\\\"),

			'"' => Out.push_str("\\\""),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			Other => Out.push(Other),
		}
	}

	Out.push('"');

	Out
}

/// Render the typed compile-time Mountain projections of the API rows and the
/// d.ts inventory/surface pairs.
///
/// # Errors
///
/// Returns a message when a generated file cannot be written.
pub(super) fn Emit_Mountain(
	API:&[Store::Upstream::VSCodeAPI::Type],

	Dts:&crate::Schema::Inventory::Dts::Struct,
) -> Result<(), String> {
	let mut Sorted:Vec<&Store::Upstream::VSCodeAPI::Type> =
		API.iter().collect();

	Sorted.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	let mut Out = String::new();

	Out.push_str(
		"// Generated by `Rest Inspect Fact` from the pinned vscode.d.ts; do not edit.\n\
//\n\
// Source: Target/Knowledge.redb (Store::Upstream::VSCodeAPI rows).\n\
//\n\
// Typed compile-time projection of the declared `vscode.d.ts` API signature\n\
// rows consumed by `IPC::ReactorSchema`; regenerate with `Rest Inspect Fact`.\n\n\
/// One declared `vscode.d.ts` API signature row.\n\
pub struct Row {\n\
\tpub ID:&'static str,\n\
\tpub Plane:&'static str,\n\
\tpub Mechanism:&'static str,\n\
\tpub Key:&'static str,\n\
\tpub Method:&'static str,\n\
\tpub Signature:&'static str,\n\
\tpub Owner:&'static str,\n\
\tpub Provider:&'static str,\n\
\tpub Source:&'static str,\n\
\tpub Status:&'static str,\n\
\tpub Derivation:&'static str,\n\
}\n\n\
/// Every declared `vscode.d.ts` API signature row, in store key order.\n\
pub const Rows:&[Row] = &[\n",
	);

	for Each in &Sorted {
		Out.push_str(&format!(
			"\tRow {{ ID: {}, Plane: {}, Mechanism: {}, Key: {}, Method: {}, Signature: {}, Owner: {}, Provider: {}, Source: {}, Status: {}, Derivation: {} }},\n",

			Literal(&Each.ID),

			Literal(&Each.Plane),

			Literal(&Each.Mechanism),

			Literal(&Each.Key),

			Literal(&Each.Method),

			Literal(&Each.Signature),

			Literal(&Each.Owner),

			Literal(&Each.Provider),

			Literal(&Each.Source),

			Literal(&Each.Status),

			Literal(&Each.Derivation),
		));
	}

	Out.push_str("];\n");

	Hosted::File::WriteChangedAtomic::Fn(
		std::path::Path::new(Mountain_API_Path),
		&Out,
	)?;

	let mut Out = String::new();

	Out.push_str(&format!(
		"// Generated by `Rest Inspect Fact` from the pinned vscode.d.ts; do not edit.\n\
//\n\
// Source: Target/Knowledge.redb (Store::Upstream::VSCodeDTS and VSCodeDTSSurface rows).\n\
//\n\
// Typed compile-time projection of the `vscode.d.ts` inventory and exported\n\
// namespace surface pairs consumed by `IPC::ReactorSchema`; regenerate with `Rest Inspect Fact`.\n\n\
/// One exported `vscode.d.ts` namespace member pair.\n\
pub struct Entry {{\n\
\tpub Namespace:&'static str,\n\
\tpub Name:&'static str,\n\
}}\n\n\
/// Exported top-level namespace declarations.\n\
pub const Namespaces:usize = {};\n\n\
/// Exported top-level non-namespace declarations.\n\
pub const Declarations:usize = {};\n\n\
/// Exported declarations directly inside top-level namespaces.\n\
pub const Members:usize = {};\n\n\
/// Every exported namespace member pair, in source order.\n\
pub const Surface:&[Entry] = &[\n",
		Dts.Namespaces, Dts.Declarations, Dts.Members,
	));

	for (Namespace, Name) in &Dts.Surface {
		Out.push_str(&format!(
			"\tEntry {{ Namespace: {}, Name: {} }},\n",
			Literal(Namespace),
			Literal(Name),
		));
	}

	Out.push_str("];\n");

	Hosted::File::WriteChangedAtomic::Fn(
		std::path::Path::new(Mountain_Dts_Path),
		&Out,
	)?;

	Ok(())
}

use std::{collections::BTreeMap, path::Path};
