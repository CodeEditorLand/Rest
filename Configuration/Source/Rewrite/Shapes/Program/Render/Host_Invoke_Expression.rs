//! # Rewrite::Shapes::Program::Render::Host_Invoke_Expression


/// The `Invoke` binding expression of the active host template (or the
/// bridge-provided host seam when no active template or no `Invoke` binding
/// exists).
///
/// The binding names `globalThis.__LAND_HOST__`, the host object the route's
/// Sky bridge installs before the workbench boots: the Tauri host on the
/// default route, the `Vine.RendererService` bridge on `VineGRPC`/`VineGRPCWeb`
/// and the browser host on a browser route. No Tauri global is probed here.
pub fn Fn() -> String {
	let Template = Store::Interface::Host::Declaration::Template::Defaults()
		.into_iter()
		.find(|Each| Each.State == "Active");

	match Template.and_then(|Each| {
	Store::Interface::Host::Declaration::Template::Binding_For::Fn(&Each, "Invoke").map(String::from)
	}) {
		Some(Expr) => format!("({Expr})"),

		None => String::from("(globalThis.__LAND_HOST__?.Invoke)"),
	}
}

use oxc_allocator::Allocator;
use oxc_ast::ast::ArrayPatternElement;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ExpressionStatement;
use oxc_ast::ast::MemberExpression;
use oxc_ast::ast::NewExpression;
use oxc_ast::ast::ObjectPattern;
use oxc_ast::ast::VariableDeclaration;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_span::SourceType;

use crate::Patch;
use crate::Rewrite::Shapes::Program::Render::Template::Fn as Template;
