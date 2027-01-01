//! # Prerequisite::ExtensionPoint::Index::Argument: the name an argument supplies
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: the name an argument would supply, if it is a
//!   string literal or a static member property; empty otherwise.
//!
//! ## Limits
//!
//! - A non-literal, non-member argument yields an empty name.

/// The name an argument would supply, if it is a literal or a member name.
pub(crate) fn Fn(Value: &ast::Argument<'_>) -> String {
	match Value {
		ast::Argument::StringLiteral(Text) => {
			R!(Text.value.as_str() |> Map(|Each| Each.to_string()) |> Default)
		},

		// `ChatPromptFilesContribution.chatAgents` - the enum's member name is
		// the extension point name.
		ast::Argument::StaticMemberExpression(Member) => {
			Member.property.name.to_string()
		},

		_ => String::new(),
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;
