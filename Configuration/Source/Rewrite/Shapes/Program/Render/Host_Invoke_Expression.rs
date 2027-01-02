//! # Rewrite::Shapes::Program::Render::Host_Invoke_Expression: the `Invoke` binding expression of the active host template (or the bridge-provided host seam when no active template or no `Invoke` binding exists)

/// The `Invoke` binding expression of the active host template (or the
/// bridge-provided host seam when no active template or no `Invoke` binding
/// exists).
///
/// The binding names `globalThis.__LAND_HOST__`, the host object the route's
/// Sky bridge installs before the workbench boots: the Tauri host on the
/// default route, the `Vine.RendererService` bridge on `VinegRPC`/`VinegRPCWeb`
/// and the browser host on a browser route. No Tauri global is probed here.
pub fn Fn() -> &'static str {
	static Expression: LazyLock<String> = LazyLock::new(Build);

	Expression.as_str()
}

/// Build the active host template's `Invoke` expression once.
fn Build() -> String {
	let Template = Store::Interface::Host::Declaration::Template::Defaults()
		.into_iter()
		.find(|Each| Each.State == "Active");

	match Template.and_then(|Each| {
		Store::Interface::Host::Declaration::Template::Binding_For::Fn(
			&Each, "Invoke",
		)
		.map(String::from)
	}) {
		Some(Expr) => format!("({Expr})"),

		None => String::from("(globalThis.__LAND_HOST__?.Invoke)"),
	}
}

use std::sync::LazyLock;

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{
				ArrayPatternElement,
				BindingPattern,
				CallExpression,
				Expression,
				ExpressionStatement,
				MemberExpression,
				NewExpression,
				ObjectPattern,
				VariableDeclaration,
			},
			SourceType,
		},
		Traverse::{Visit, walk},
	},
};

use crate::Rewrite::Shapes::Program::Render::Template::Fn as Template;
