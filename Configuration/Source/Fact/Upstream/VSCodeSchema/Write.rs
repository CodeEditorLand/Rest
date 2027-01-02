//! # Fact::Upstream::VSCodeSchema::Write: publish the derived VS Code facts as typed store rows
//!
//! ## Contract
//!
//! - `Publish(<Store>, <Model>, <Protocol>, <Inventory>, <Dts>, <API>, <Types>,
//!   <Proxies>) -> Result<usize, String>`: converts every derived VS Code
//!   side-pass fact into its typed `Store::Upstream::VSCode*` rows, replaces
//!   the tables in `Target/Knowledge.redb` inside one
//!   `Store::Shard::Publish::Fn(Upstream)` transaction (joining an enclosing
//!   side-pass batch and deferring its seal) and returns the number of rows
//!   published. No JSON fact file is written.
//! - `Emit_Mountain(<API>, <Dts>) -> Result<(), String>`: renders the typed
//!   compile-time Rust projection of the `vscode-api` rows and the
//!   `vscode.d.ts` inventory/surface pairs into
//!   `Element/Mountain/Configuration/Generated/Fact/{VSCodeAPI,VSCodeDts}.rs`
//!   through `Hosted::File::Writes::WriteChanged`; both tables use one shared string
//!   pool, index columns and a const `Build_*` builder.
//! - `MUST` refuse a duplicate protocol method or schema method key naming the
//!   key.
//!
//! ## Limits
//!
//! - Mapping and projection only; the derivation stays in `Fn`.
//! - The Mountain projection is rendered from the typed rows, never from a JSON
//!   document.

/// Relative path of the generated Mountain API projection.
pub(super) const Mountain_API_Path: &str =
	"../Mountain/Configuration/Generated/Fact/VSCodeAPI.rs";

/// Relative path of the generated Mountain d.ts projection.
pub(super) const Mountain_Dts_Path: &str =
	"../Mountain/Configuration/Generated/Fact/VSCodeDts.rs";

/// Publish every derived VS Code fact as typed store rows.
///
/// # Errors
///
/// Returns a message when a row key repeats or a typed table cannot be
/// written.
pub(super) fn Publish(
	Store_Path: &Path,

	Model: &crate::Schema::Shape::Model::ShapeModelRow,

	Protocol: &crate::Schema::Protocol::SchemaProtocolRow,

	Inventory: &crate::Schema::Inventory::Protocol::InventoryProtocol,

	Dts: &crate::Schema::Inventory::Dts::InventoryDts,

	API: &[Store::Inventory::Surface::Type],

	Types: &[Store::Contract::Schema::Type],

	Proxies: &[Store::Contract::Proxy::Type],
) -> Result<usize, String> {
	Store::Shard::Publish::Fn(
		Store_Path,
		Store::Shard::Enum::StoreShardEnum::Upstream,
		|| {
			Publish_Rows(
				Store_Path, Model, Protocol, Inventory, Dts, API, Types,
				Proxies,
			)
		},
	)
}

/// Publish the prepared rows inside the active Upstream shard transaction.
fn Publish_Rows(
	Store_Path: &Path,

	Model: &crate::Schema::Shape::Model::ShapeModelRow,

	Protocol: &crate::Schema::Protocol::SchemaProtocolRow,

	Inventory: &crate::Schema::Inventory::Protocol::InventoryProtocol,

	Dts: &crate::Schema::Inventory::Dts::InventoryDts,

	API: &[Store::Inventory::Surface::Type],

	Types: &[Store::Contract::Schema::Type],

	Proxies: &[Store::Contract::Proxy::Type],
) -> Result<usize, String> {
	let mut Count = 0usize;

	// --- protocol --------------------------------------------------------
	let Channels: Vec<Store::Upstream::VSCodeProtocolChannel::Type> = Protocol
		.Channels
		.iter()
		.map(|(Name, Channel)| {
			Store::Upstream::VSCodeProtocolChannel::Type {
				Name: Name.clone(),

				ContextKey: Channel.Context_Key.clone(),

				Shape: Channel.Shape.clone(),

				Methods: Channel
					.Methods
					.iter()
					.map(|(Method, _)| Method.clone())
					.collect(),
			}
		})
		.collect();

	Count += Channels.len();

	Store::Upstream::VSCodeProtocolChannel::Write(Store_Path, &Channels)?;

	let Shapes: Vec<Store::Upstream::VSCodeProtocolShape::Type> = Protocol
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
				Name: Name.clone(),

				Extends: Shape.Extends.clone(),

				Methods,
			}
		})
		.collect();

	Count += Shapes.len();

	Store::Upstream::VSCodeProtocolShape::Write(Store_Path, &Shapes)?;

	let mut Methods: BBTreeMap<
		String,
		Store::Upstream::VSCodeProtocolMethod::Type,
	> = BBTreeMap::new();

	for (Shape_Name, Shape) in Protocol.Shapes.iter() {
		for (Method_Name, Signature) in Shape.Methods.iter() {
			let Row = Store::Upstream::VSCodeProtocolMethod::Type {
				Owner: Shape_Name.clone(),

				OwnerKind: String::from("Shape"),

				Method: Method_Name.clone(),

				Channel: Signature.Channel.clone(),

				Params: Signature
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

				ParamTypes: Signature.Param_Types.iter().cloned().collect(),

				Return: Signature.Return.clone(),

				ReturnNames: Signature.Return_Names.iter().cloned().collect(),

				ReturnOptionalThenable: Signature.Return_Optional_Thenable,

				ReturnVoid: Signature.Return_Void,

				TypeParams: Signature.Type_Params.clone(),

				Event: Signature.Event,

				Register: Signature.Register,
			};

			let Key = format!("Shape@{Shape_Name}@{Method_Name}");

			if Methods.insert(Key.clone(), Row).is_some() {
				return Err(format!(
					"vscode protocol method key {Key} repeats"
				));
			}
		}
	}

	let Methods: Vec<Store::Upstream::VSCodeProtocolMethod::Type> =
		Methods.into_values().collect();

	Count += Methods.len();

	Store::Upstream::VSCodeProtocolMethod::Write(Store_Path, &Methods)?;

	let Aliases: Vec<Store::Upstream::VSCodeProtocolAlias::Type> = Protocol
		.Aliases
		.iter()
		.map(|(Key, Value)| {
			Store::Upstream::VSCodeProtocolAlias::Type {
				Key: Key.clone(),

				Value: Value.clone(),
			}
		})
		.collect();

	Count += Aliases.len();

	Store::Upstream::VSCodeProtocolAlias::Write(Store_Path, &Aliases)?;

	let Proxy_Order: Vec<Store::Upstream::VSCodeProtocolProxyOrder::Type> =
		Protocol
			.Proxy_Order
			.iter()
			.enumerate()
			.map(|(Index, Name)| {
				Store::Upstream::VSCodeProtocolProxyOrder::Type {
					Index: Index as u32,

					Name: Name.clone(),
				}
			})
			.collect();

	Count += Proxy_Order.len();

	Store::Upstream::VSCodeProtocolProxyOrder::Write(Store_Path, &Proxy_Order)?;

	let Proxy_Rows: Vec<Store::Upstream::VSCodeProtocolProxy::Type> = Proxies
		.iter()
		.map(|Each| {
			Store::Upstream::VSCodeProtocolProxy::Type {
				ID: Each.ID.clone(),

				Interface: Each.Interface.clone(),

				Module: Each.Module.clone(),

				Line: Each.Line,

				SourceSHA256: Each.SourceSHA256.clone(),

				Side: Each.Side.clone(),

				Derivation: Each.Derivation.clone(),
			}
		})
		.collect();

	Count += Proxy_Rows.len();

	Store::Upstream::VSCodeProtocolProxy::Write(Store_Path, &Proxy_Rows)?;

	let Inventory_Row = Store::Upstream::VSCodeProtocolInventory::Type {
		Key: String::from("protocol"),

		Shapes: Inventory.Shapes,

		ShapeNames: Inventory.Shape_Names.clone(),

		ShapeMethods: Inventory
			.Shape_Methods
			.iter()
			.map(|(Name, Methods)| (Name.clone(), Methods.clone()))
			.collect(),

		DollarMethods: Inventory.Dollar_Methods,

		RegisterMethods: Inventory.Register_Methods,

		ProxyIdentifiers: Inventory.Proxy_Identifiers,
	};

	Count += 1;

	Store::Upstream::VSCodeProtocolInventory::Write(
		Store_Path,
		&[Inventory_Row],
	)?;

	// --- language-feature schema ----------------------------------------
	let Interfaces: Vec<Store::Upstream::VSCodeSchemaInterface::Type> = Model
		.Interfaces
		.iter()
		.map(|Interface| {
			Store::Upstream::VSCodeSchemaInterface::Type {
				Name: Interface.Name.clone(),

				Fields: Interface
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

				Methods: Interface
					.Methods
					.iter()
					.map(|Method| Method.Name.clone())
					.collect(),
			}
		})
		.collect();

	Count += Interfaces.len();

	Store::Upstream::VSCodeSchemaInterface::Write(Store_Path, &Interfaces)?;

	let mut Schema_Methods: BBTreeMap<
		String,
		Store::Upstream::VSCodeSchemaMethod::Type,
	> = BBTreeMap::new();

	let mut Push_Method =
		|Method: &crate::Schema::Shape::Method::ShapeMethod,

		 Schema_Methods: &mut BBTreeMap<
			String,
			Store::Upstream::VSCodeSchemaMethod::Type,
		>|
		 -> Result<(), String> {
			let Key = format!("{}@{}", Method.Namespace, Method.Name);

			if Schema_Methods
				.insert(
					Key.clone(),
					Store::Upstream::VSCodeSchemaMethod::Type {
						Owner: Method.Namespace.clone(),

						Name: Method.Name.clone(),

						Params: Method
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

						Return: Method.Return.clone(),

						Signature: Method.Signature.clone(),

						Targets: Method.Target.clone(),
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

	let Schema_Methods: Vec<Store::Upstream::VSCodeSchemaMethod::Type> =
		Schema_Methods.into_values().collect();

	Count += Schema_Methods.len();

	Store::Upstream::VSCodeSchemaMethod::Write(Store_Path, &Schema_Methods)?;

	let API_Rows: Vec<Store::Upstream::VSCodeSchemaAPI::Type> = Model
		.API
		.iter()
		.enumerate()
		.map(|(Index, Entry)| {
			Store::Upstream::VSCodeSchemaAPI::Type {
				Index: Index as u32,

				Namespace: Entry.Namespace.clone(),

				Name: Entry.Name.clone(),

				Params: Entry
					.Params
					.iter()
					.map(|Param| {
						Store::Upstream::VSCodeSchemaAPI::VSCodeSchemaAPIParam {
							Name: Param.Name.clone(),

							Type: Param.Type.clone(),

							Optional: Param.Optional,
						}
					})
					.collect(),

				Returns: Entry.Returns.clone(),
			}
		})
		.collect();

	Count += API_Rows.len();

	Store::Upstream::VSCodeSchemaAPI::Write(Store_Path, &API_Rows)?;

	let mut Schema_Types: Vec<Store::Upstream::VSCodeSchemaType::Type> =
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
				Index: Schema_Types.len() as u32,

				Kind: Kind.to_string(),

				Name: Name.clone(),
			});
		}
	}

	Count += Schema_Types.len();

	Store::Upstream::VSCodeSchemaType::Write(Store_Path, &Schema_Types)?;

	let Schema_Meta = Store::Upstream::VSCodeSchemaMeta::Type {
		Key: String::from("schema"),

		Interfaces: Model.Interfaces.len(),

		Methods: Schema_Methods.len(),

		API: Model.API.len(),

		Types: Schema_Types.len(),
	};

	Count += 1;

	Store::Upstream::VSCodeSchemaMeta::Write(Store_Path, &[Schema_Meta])?;

	// --- declared types, API signature rows and d.ts inventory -----------
	let Type_Rows: Vec<Store::Upstream::VSCodeType::Type> = Types
		.iter()
		.map(|Each| {
			Store::Upstream::VSCodeType::Type {
				ID: Each.ID.clone(),

				Kind: Each.Kind.clone(),

				Name: Each.Name.clone(),

				Module: Each.Module.clone(),

				Line: Each.Line,

				SourceSHA256: Each.SourceSHA256.clone(),

				Side: Each.Side.clone(),

				Extends: Each.Extends.clone(),

				Members: Each
					.Members
					.iter()
					.map(|Member| {
						Store::Upstream::VSCodeType::VSCodeTypeMember {
							Name: Member.Name.clone(),

							Kind: Member.Kind.clone(),

							Signature: Member.Signature.clone(),
						}
					})
					.collect(),

				Holes: Each
					.Holes
					.iter()
					.map(|Hole| {
						Store::Upstream::VSCodeType::VSCodeTypeHole {
							Expected: Hole.Expected.clone(),

							Text: Hole.Text.clone(),
						}
					})
					.collect(),

				Derivation: Each.Derivation.clone(),
			}
		})
		.collect();

	Count += Type_Rows.len();

	Store::Upstream::VSCodeType::Write(Store_Path, &Type_Rows)?;

	let Signature_Rows: Vec<Store::Upstream::VSCodeAPI::Type> = API
		.iter()
		.map(|Each| {
			Store::Upstream::VSCodeAPI::Type {
				ID: Each.ID.clone(),

				Plane: Each.Plane.clone(),

				Mechanism: Each.Mechanism.clone(),

				Key: Each.Key.clone(),

				Method: Each.Method.clone(),

				Signature: Each.Signature.clone(),

				Owner: Each.Owner.clone(),

				Provider: Each.Provider.clone(),

				Source: Each.Source.clone(),

				Status: Each.Status.clone(),

				Derivation: Each.Derivation.clone(),
			}
		})
		.collect();

	Count += Signature_Rows.len();

	Store::Upstream::VSCodeAPI::Write(Store_Path, &Signature_Rows)?;

	let Dts_Row = Store::Upstream::VSCodeDTS::Type {
		Key: String::from("vscode-dts"),

		Namespaces: Dts.Namespaces,

		Declarations: Dts.Declarations,

		Members: Dts.Members,
	};

	Count += 1;

	Store::Upstream::VSCodeDTS::Write(Store_Path, &[Dts_Row])?;

	let Surface_Rows: Vec<Store::Upstream::VSCodeDTSSurface::Type> = Dts
		.Surface
		.iter()
		.enumerate()
		.map(|(Index, Member)| {
			Store::Upstream::VSCodeDTSSurface::Type {
				Index: Index as u32,

				Namespace: Member.Namespace.clone(),

				Name: Member.Name.clone(),

				Kind: Member.Kind.clone(),

				Documentation: Member.Documentation.clone(),
			}
		})
		.collect();

	Count += Surface_Rows.len();

	Store::Upstream::VSCodeDTSSurface::Write(Store_Path, &Surface_Rows)?;

	Emit_Mountain(&Signature_Rows, Dts)?;

	Ok(Count)
}

/// Escape one Rust string literal.
fn Literal(Text: &str) -> String {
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

/// Intern one string into the shared pool and return its `u16` index.
fn Intern<'a>(Pool: &mut Vec<&'a str>, Value: &'a str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| *Each == Value) {
		return Index as u16;
	}

	Pool.push(Value);

	(Pool.len() - 1) as u16
}

/// Intern one string into a small pool and return its `u8` index.
fn Byte_Intern<'a>(Pool: &mut Vec<&'a str>, Value: &'a str) -> u8 {
	if let Some(Index) = Pool.iter().position(|Each| *Each == Value) {
		return Index as u8;
	}

	Pool.push(Value);

	(Pool.len() - 1) as u8
}

/// Append one string array declaration.
fn Push_Strings(Out: &mut String, Name: &str, Values: &[&str]) {
	let _ = write!(
		Out,
		"/// Packed vscode API column {Name}.\nconst {}:&[&'static str] = &[\n",
		Name
	);

	for Value in Values {
		let _ = write!(Out, "\t{},\n", Literal(Value));
	}

	Out.push_str("];\n\n");
}

/// Append one `u16` column declaration, sixteen values per line.
fn Push_Column_U16(Out: &mut String, Name: &str, Values: &[u16]) {
	let _ = write!(
		Out,
		"/// Packed vscode API column {Name}.\nconst {Name}:&[u16] = &[\n"
	);

	for Chunk in Values.chunks(16) {
		let _ = write!(Out, "\t");

		for (Index, Each) in Chunk.iter().enumerate() {
			if Index > 0 {
				let _ = write!(Out, ", ");
			}

			let _ = write!(Out, "{}", Each);
		}

		let _ = write!(Out, ",\n");
	}

	Out.push_str("];\n\n");
}

/// Append one `u8` column declaration, sixteen values per line.
fn Push_Column_U8(Out: &mut String, Name: &str, Values: &[u8]) {
	let _ = write!(
		Out,
		"/// Packed vscode API column {Name}.\nconst {Name}:&[u8] = &[\n"
	);

	for Chunk in Values.chunks(16) {
		let _ = write!(Out, "\t");

		for (Index, Each) in Chunk.iter().enumerate() {
			if Index > 0 {
				let _ = write!(Out, ", ");
			}

			let _ = write!(Out, "{}", Each);
		}

		let _ = write!(Out, ",\n");
	}

	Out.push_str("];\n\n");
}

/// Render the typed compile-time Mountain projections of the API rows and the
/// d.ts inventory/surface pairs.
///
/// # Errors
///
/// Returns a message when a generated file cannot be written.
pub(super) fn Emit_Mountain(
	API: &[Store::Upstream::VSCodeAPI::Type],

	Dts: &crate::Schema::Inventory::Dts::InventoryDts,
) -> Result<(), String> {
	let mut Sorted: Vec<&Store::Upstream::VSCodeAPI::Type> =
		API.iter().collect();

	Sorted.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	let mut Out = String::new();

	Out.push_str(
		"//! # Generated::Fact::VSCodeAPI: typed compile-time projection of the declared `vscode.d.ts` API signature rows\n\
//!\n\
//! ## Contract\n\
//!\n\
//! - `Rows` exposes one row per declared `vscode.d.ts` API signature row read from `Target/Knowledge.redb` (`Store::Upstream::VSCodeAPI` rows), sorted by `ID` and consumed by `IPC::ReactorSchema` at compile time.\n\
//! - The rows are built from one shared string pool, packed index columns and a const `Build_Rows` builder.\n\
//! - `MUST NOT` be edited by hand: `Rest Inspect Fact` writes this file.\n\
//!\n\
//! ## Limits\n\
//!\n\
//! - Only as current as the last `Rest Inspect Fact` run from the pinned `vscode.d.ts`; no declaration text is read at run time.\n\
// Generated by `Rest Inspect Fact` from the pinned vscode.d.ts; do not edit.\n\
// Source: Target/Knowledge.redb (Store::Upstream::VSCodeAPI rows).\n\
// Regenerate: Rest Inspect Fact\n\n\
/// One declared `vscode.d.ts` API signature row.\n\
#[derive(Clone, Copy, Debug)]\n\
pub struct Row {\n\
	pub ID:&'static str,\n\
	pub Plane:&'static str,\n\
	pub Mechanism:&'static str,\n\
	pub Key:&'static str,\n\
	pub Method:&'static str,\n\
	pub Signature:&'static str,\n\
	pub Owner:&'static str,\n\
	pub Provider:&'static str,\n\
	pub Source:&'static str,\n\
	pub Status:&'static str,\n\
	pub Derivation:&'static str,\n\
}\n\n",
	);

	let mut Pool: Vec<&str> = Vec::new();

	let mut ID_Column: Vec<u16> = Vec::new();

	let mut Key_Column: Vec<u16> = Vec::new();

	let mut Signature_Column: Vec<u16> = Vec::new();

	let mut Method_Column: Vec<u16> = Vec::new();

	let mut Owner_Column: Vec<u16> = Vec::new();

	let mut Plane_Pool: Vec<&str> = Vec::new();

	let mut Plane_Column: Vec<u8> = Vec::new();

	let mut Mechanism_Pool: Vec<&str> = Vec::new();

	let mut Mechanism_Column: Vec<u8> = Vec::new();

	let mut Provider_Pool: Vec<&str> = Vec::new();

	let mut Provider_Column: Vec<u8> = Vec::new();

	let mut Source_Pool: Vec<&str> = Vec::new();

	let mut Source_Column: Vec<u8> = Vec::new();

	let mut Status_Pool: Vec<&str> = Vec::new();

	let mut Status_Column: Vec<u8> = Vec::new();

	let mut Derivation_Pool: Vec<&str> = Vec::new();

	let mut Derivation_Column: Vec<u8> = Vec::new();

	for Each in &Sorted {
		ID_Column.push(Intern(&mut Pool, &Each.ID));

		Key_Column.push(Intern(&mut Pool, &Each.Key));

		Signature_Column.push(Intern(&mut Pool, &Each.Signature));

		Method_Column.push(Intern(&mut Pool, &Each.Method));

		Owner_Column.push(Intern(&mut Pool, &Each.Owner));

		Plane_Column.push(Byte_Intern(&mut Plane_Pool, &Each.Plane));

		Mechanism_Column
			.push(Byte_Intern(&mut Mechanism_Pool, &Each.Mechanism));

		Provider_Column.push(Byte_Intern(&mut Provider_Pool, &Each.Provider));

		Source_Column.push(Byte_Intern(&mut Source_Pool, &Each.Source));

		Status_Column.push(Byte_Intern(&mut Status_Pool, &Each.Status));

		Derivation_Column
			.push(Byte_Intern(&mut Derivation_Pool, &Each.Derivation));
	}

	Push_Strings(&mut Out, "STRINGS", &Pool);

	Push_Column_U16(&mut Out, "ROW_ID", &ID_Column);

	Push_Column_U16(&mut Out, "ROW_KEY", &Key_Column);

	Push_Column_U16(&mut Out, "ROW_SIGNATURE", &Signature_Column);

	Push_Column_U16(&mut Out, "ROW_METHOD", &Method_Column);

	Push_Column_U16(&mut Out, "ROW_OWNER", &Owner_Column);

	Push_Strings(&mut Out, "PLANE_STRINGS", &Plane_Pool);

	Push_Column_U8(&mut Out, "PLANE", &Plane_Column);

	Push_Strings(&mut Out, "MECHANISM_STRINGS", &Mechanism_Pool);

	Push_Column_U8(&mut Out, "MECHANISM", &Mechanism_Column);

	Push_Strings(&mut Out, "PROVIDER_STRINGS", &Provider_Pool);

	Push_Column_U8(&mut Out, "PROVIDER", &Provider_Column);

	Push_Strings(&mut Out, "SOURCE_STRINGS", &Source_Pool);

	Push_Column_U8(&mut Out, "SOURCE", &Source_Column);

	Push_Strings(&mut Out, "STATUS_STRINGS", &Status_Pool);

	Push_Column_U8(&mut Out, "STATUS", &Status_Column);

	Push_Strings(&mut Out, "DERIVATION_STRINGS", &Derivation_Pool);

	Push_Column_U8(&mut Out, "DERIVATION", &Derivation_Column);

	Out.push_str("const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	let Count = Sorted.len();

	let _ = write!(
		Out,
		"const fn Build_Rows() -> [Row; {}] {{\n\tlet mut Out:[Row; {}] = [Row {{\n\t\tID:\"\",\n\t\tPlane:\"\",\n\t\tMechanism:\"\",\n\t\tKey:\"\",\n\t\tMethod:\"\",\n\t\tSignature:\"\",\n\t\tOwner:\"\",\n\t\tProvider:\"\",\n\t\tSource:\"\",\n\t\tStatus:\"\",\n\t\tDerivation:\"\",\n\t}}; {}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {} {{\n\t\tOut[Index] = Row {{\n\t\t\tID:Text(STRINGS, ROW_ID, Index),\n\t\t\tPlane:PLANE_STRINGS[PLANE[Index] as usize],\n\t\t\tMechanism:MECHANISM_STRINGS[MECHANISM[Index] as usize],\n\t\t\tKey:Text(STRINGS, ROW_KEY, Index),\n\t\t\tMethod:Text(STRINGS, ROW_METHOD, Index),\n\t\t\tSignature:Text(STRINGS, ROW_SIGNATURE, Index),\n\t\t\tOwner:Text(STRINGS, ROW_OWNER, Index),\n\t\t\tProvider:PROVIDER_STRINGS[PROVIDER[Index] as usize],\n\t\t\tSource:SOURCE_STRINGS[SOURCE[Index] as usize],\n\t\t\tStatus:STATUS_STRINGS[STATUS[Index] as usize],\n\t\t\tDerivation:DERIVATION_STRINGS[DERIVATION[Index] as usize],\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tOut\n}}\n\n",
		Count, Count, Count, Count
	);

	Out.push_str("/// Every declared `vscode.d.ts` API signature row, in store key order.\npub const Rows:&[Row] = &Build_Rows();\n");

	Hosted::File::Writes::WriteChanged::Fn(
		std::path::Path::new(Mountain_API_Path),
		&Out,
	)?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(std::path::Path::new(
		Mountain_API_Path,
	));

	let mut Out = String::new();

	let _ = write!(
		Out,
		"//! # Generated::Fact::VSCodeDts: typed compile-time projection of the `vscode.d.ts` inventory and exported namespace surface pairs\n\
//!\n\
//! ## Contract\n\
//!\n\
//! - `Namespaces`, `Declarations` and `Members` count the exported top-level namespace declarations, the exported top-level non-namespace declarations and the exported declarations directly inside top-level namespaces.\n\
//! - `Entry` and `Surface` expose one pair per exported namespace member, in source order, for `IPC::ReactorSchema` at compile time.\n\
//! - `MUST NOT` be edited by hand: `Rest Inspect Fact` writes this file.\n\
//!\n\
//! ## Limits\n\
//!\n\
//! - Only as current as the last `Rest Inspect Fact` run from the pinned `vscode.d.ts`; no declaration text is read at run time.\n\
// Generated by `Rest Inspect Fact` from the pinned vscode.d.ts; do not edit.\n\
// Source: Target/Knowledge.redb (Store::Upstream::VSCodeDTS and VSCodeDTSSurface rows).\n\
// Regenerate: Rest Inspect Fact\n\n\
/// One exported `vscode.d.ts` namespace member pair.\n\
#[derive(Clone, Copy, Debug)]\n\
pub struct Entry {{\n\
\tpub Namespace:&'static str,\n\
\tpub Name:&'static str,\n\
}}\n\n\
/// Exported top-level namespace declarations.\n\
pub const Namespaces:usize = {};\n\n\
/// Exported top-level non-namespace declarations.\n\
pub const Declarations:usize = {};\n\n\
/// Exported declarations directly inside top-level namespaces.\n\
pub const Members:usize = {};\n\n",
		Dts.Namespaces, Dts.Declarations, Dts.Members,
	);

	let mut Pool: Vec<&str> = Vec::new();

	let mut Namespace_Column: Vec<u16> = Vec::new();

	let mut Name_Column: Vec<u16> = Vec::new();

	for Member in &Dts.Surface {
		Namespace_Column.push(Intern(&mut Pool, &Member.Namespace));

		Name_Column.push(Intern(&mut Pool, &Member.Name));
	}

	Push_Strings(&mut Out, "STRINGS", &Pool);

	Push_Column_U16(&mut Out, "SURFACE_NAMESPACE", &Namespace_Column);

	Push_Column_U16(&mut Out, "SURFACE_NAME", &Name_Column);

	Out.push_str("const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	let Count = Dts.Surface.len();

	let _ = write!(
		Out,
		"const fn Build_Surface() -> [Entry; {}] {{\n\tlet mut Out:[Entry; {}] = [Entry {{ Namespace:\"\", Name:\"\" }}; {}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {} {{\n\t\tOut[Index] = Entry {{\n\t\t\tNamespace:Text(STRINGS, SURFACE_NAMESPACE, Index),\n\t\t\tName:Text(STRINGS, SURFACE_NAME, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tOut\n}}\n\n",
		Count, Count, Count, Count
	);

	Out.push_str("/// Every exported namespace member pair, in source order.\npub const Surface:&[Entry] = &Build_Surface();\n");

	Hosted::File::Writes::WriteChanged::Fn(
		std::path::Path::new(Mountain_Dts_Path),
		&Out,
	)?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(std::path::Path::new(
		Mountain_Dts_Path,
	));

	Ok(())
}

use std::{fmt::Write as _, path::Path};

use bbtree::unsync::BBTreeMap;
