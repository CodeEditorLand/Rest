//! # Rest::Test::SurfaceFact::Schema::DeclaredProxiesCollectorMapsProtocolChannels: declared proxy contract
//!
//! ## Contract
//!
//! - Each declared protocol channel becomes one proxy row whose ID is the
//!   channel name and whose Interface is the channel shape.
//! - Absent line/module metadata is explicit (`Line` is `None`, `Module` is
//!   empty), and Derivation is non-empty (L7).
//! - Row count equals the number of declared channels (coverage invariant).

#[test]
pub fn Fn() {

	let mut Protocol = LibraryRest::Schema::Protocol::SchemaProtocolRow::default();

	Protocol.Channels.insert(
		String::from("MainThreadCommands"),

		LibraryRest::Schema::Protocol::Shape::Channel::ShapeChannelRow {
			Name: String::from("MainThreadCommands"),
			Context_Key: String::from("MainThreadCommands"),
			Shape: String::from("MainThreadCommandsShape"),
			Methods: bbtree::unsync::BBTreeMap::new(),
		},
	);

	let Rows = LibraryRest::Fact::Declaration::Proxies::Declared::Fn(&Protocol);

	assert_eq!(Rows.len(), Protocol.Channels.len());

	let Row = &Rows[0];

	assert_eq!(Row.ID, "MainThreadCommands");

	assert_eq!(Row.Interface, "MainThreadCommandsShape");

	assert!(!Row.Derivation.is_empty());

	assert!(Row.Line.is_none());

	assert!(Row.Module.is_empty());
}

use oxc_allocator::Allocator;

use oxc_span::SourceType;

use crate::Support::Text::Const as Text;
