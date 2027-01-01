//! # Schema::Protocol: `extHost.protocol.ts` channel + signature model
//!
//! ## Contract
//!
//! - `Parse(<Text>, <Path>) -> Result<Protocol, String>`: parses
//!   `extHost.protocol.ts` with Rest/OXC and derives channels, aliases, all
//!   `*Shape` interfaces (including `ExtHost*` and digit-suffixed `Shape2`) and
//!   shape method signatures.
//! - `Parse_Program(<Program>, <Text>, <Path>) -> Result<Protocol, String>`:
//!   derives the same protocol model from an already parsed AST without
//!   re-parsing, so callers collecting other module facts parse once.
//! - `Signature(<Method>, <Text>) -> Host_Method`: builds parameter and return
//!   facts from one `TSMethodSignature`.
//! - `Signature_Named(<Name>, <Method>, <Text>) -> Host_Method`: the same with
//!   the exact method name, setting `Event` (`$on*`) and `Register`
//!   (`$register*`) flags.
//! - `Shape_Methods(<Shape>, <Interface>, <Text>) -> BBTreeMap<String,
//!   Host_Method>`: builds one shape's method map with exact names, flags and
//!   rich parameter/type facts.
//! - `Shape_Heritage(<Interface>, <Text>) -> Vec<String>`: records one `*Shape`
//!   interface's `extends` heritage names in source order.
//! - `Collect_Shapes(<Program>, <Text>) -> BBTreeMap<String, Shape>`: collects
//!   every `*Shape` interface without requiring `MainContext`, so inventory and
//!   protocol parsing share one shape-signature collector.
//! - `Type_Name(<Name>) -> Option<String>`: reads an identifier or qualified
//!   type name's last segment.
//! - `Collect_Type_Names(<Type>, <Out>)`: recursively collects type reference
//!   names into `Out`.
//! - `MUST` read proxy identifiers from the `MainContext` object (`MainThreadX:
//!   createProxyIdentifier<MainThreadXShape>('MainThreadX')`), retaining the
//!   exact identifier string used at runtime.
//! - `MUST` record each shape method's parameter names/types/optionality/rest,
//!   generic type parameters, return type, type reference names,
//!   `optionalThenable`, `void`, `event` and `register` flags.
//! - `MUST` record each shape's `Extends` heritage type names so downstream
//!   consumers derive inherited methods from the selected upstream source.
//! - Refuses missing `MainContext` entries or a channel whose shape interface
//!   is missing (mechanism: `Result` naming the channel and shape).
//! - Refuses unparsable source (mechanism: `Result` naming the file and
//!   diagnostics).
//!
//! ## Limits
//!
//! - `Channels`/`Aliases` cover only `MainContext` entries whose key starts
//!   with `MainThread`; `Shapes` covers every top-level `*Shape` interface
//!   (including `ExtHost*` and digit-suffixed `Shape2`).
//! - Non-method interface members and unrecognized property values are skipped.
//! - Event detection is syntactic: a method named `$on*` is flagged `Event`; no
//!   semantic Event type analysis is performed.

#[path = "Protocol/Shape.rs"]
pub mod Shape;

#[path = "Protocol/Parse.rs"]
pub mod Parse;

#[path = "Protocol/Signature.rs"]
pub mod Signature;

#[path = "Protocol/Names.rs"]
pub mod Names;

/// The parsed proxy identifier table and channel signatures.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemaProtocolRow {
	/// Canonical channel identifier -> channel info.
	#[serde(default)]
	pub Channels: BBTreeMap<String, Channel>,

	/// Context key / alias -> canonical channel identifier.
	#[serde(default)]
	pub Aliases: BBTreeMap<String, String>,

	/// Every top-level `*Shape` interface (including `ExtHost*` and `Shape2`)
	/// -> shape name and method signatures.
	#[serde(default)]
	pub Shapes: BBTreeMap<String, Shape_Struct>,

	/// `MainContext` proxy shapes in declaration order; runtime numeric
	/// channel ids are 1-based indexes into this list.
	#[serde(default)]
	pub Proxy_Order: Vec<String>,
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{
			Argument,
			BindingPattern,
			CallExpression,
			Expression,
			FormalParameter,
			ObjectExpression,
			ObjectPropertyKind,
			PropertyKey,
			TSConditionalType,
			TSFunctionType,
			TSInterfaceDeclaration,
			TSIntersectionType,
			TSMethodSignature,
			TSSignature,
			TSTupleElement,
			TSType,
			TSTypeAnnotation,
			TSTypeName,
			TSTypeReference,
			TSUnionType,
			VariableDeclarator,
		},
		GetSpan,
		Span,
	},
	Traverse::{Visit, walk},
};
use serde::{Deserialize, Serialize};

use crate::Schema::Protocol::Shape::{
	Channel::ShapeChannelRow as Channel,
	Shape::ShapeShapeRow as Shape_Struct,
};
