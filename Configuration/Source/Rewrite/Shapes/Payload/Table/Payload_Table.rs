//! # Rewrite::Shapes::Payload::Table::Payload_Table

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Payload::Contract::Entry::Struct as Entry;
use crate::Rewrite::Shapes::Payload::Entry::Workbench_Entries::Const as Workbench_Entries;
use crate::Rewrite::Shapes::Payload::Entry::WebView::Const as WebView;


/// The payload table, in the order the programs prepend.
pub(crate) const Const:[Entry; 15] = [
	Entry {
		Name:"WebViewPolyfills",

		Modules:Workbench_Entries,

	Marker:Store::Foundation::Vocabulary::Marker::Payload_WebView,

		Program:Cow::Borrowed(WebView),

		UI:false,
	}
