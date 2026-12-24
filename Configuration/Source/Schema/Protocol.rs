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
pub struct Struct {
	/// Canonical channel identifier -> channel info.
	#[serde(default)]
	pub Channels:BBTreeMap<String, Channel>,

	/// Context key / alias -> canonical channel identifier.
	#[serde(default)]
	pub Aliases:BBTreeMap<String, String>,

	/// Every top-level `*Shape` interface (including `ExtHost*` and `Shape2`)
	/// -> shape name and method signatures.
	#[serde(default)]
	pub Shapes:BBTreeMap<String, Shape_Struct>,

	/// `MainContext` proxy shapes in declaration order; runtime numeric
	/// channel ids are 1-based indexes into this list.
	#[serde(default)]
	pub Proxy_Order:Vec<String>,
}

use bbtree::unsync::BBTreeMap;
use bbtree::unsync::BBTreeSet;
use oxc_allocator::Allocator;
use oxc_ast::ast::Argument;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Expression;
use oxc_ast::ast::FormalParameter;
use oxc_ast::ast::ObjectExpression;
use oxc_ast::ast::ObjectPropertyKind;
use oxc_ast::ast::PropertyKey;
use oxc_ast::ast::TSConditionalType;
use oxc_ast::ast::TSFunctionType;
use oxc_ast::ast::TSInterfaceDeclaration;
use oxc_ast::ast::TSIntersectionType;
use oxc_ast::ast::TSMethodSignature;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::TSTupleElement;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_ast::ast::TSTypeName;
use oxc_ast::ast::TSTypeReference;
use oxc_ast::ast::TSUnionType;
use oxc_ast::ast::VariableDeclarator;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_span::GetSpan;
use oxc_span::Span;
use serde::Deserialize;
use serde::Serialize;
use crate::Schema::Protocol::Shape::Shape::Struct as Shape_Struct;
use crate::Schema::Protocol::Shape::Channel::Struct as Channel;
