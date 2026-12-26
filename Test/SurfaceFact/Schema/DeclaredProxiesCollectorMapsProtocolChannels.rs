/// Declared protocol channels become declared proxy rows.
#[test]
pub fn Fn() {

	let mut Protocol = LibraryRest::Schema::Protocol::Struct::default();

	Protocol.Channels.insert(
		String::from("MainThreadCommands"),

		LibraryRest::Schema::Protocol::Shape::Channel::Struct {
			Name:String::from("MainThreadCommands"),

			Context_Key:String::from("MainThreadCommands"),

			Shape:String::from("MainThreadCommandsShape"),

			Methods:bbtree::unsync::BBTreeMap::new(),
		},
	);

	let Rows = LibraryRest::Fact::Declaration::Proxies::Declared::Fn(&Protocol);

	assert_eq!(Rows.len(), 1);

	let Row = &Rows[0];

	assert_eq!(Row.ID, "MainThreadCommands");

	assert_eq!(Row.Interface, "MainThreadCommandsShape");

	assert_eq!(Row.Derivation, "oxc:createProxyIdentifier-declared");

	assert!(Row.Line.is_none());

	assert!(Row.Module.is_empty());
}

use oxc_allocator::Allocator;

use oxc_span::SourceType;

use crate::Support::Text::Const as Text;
