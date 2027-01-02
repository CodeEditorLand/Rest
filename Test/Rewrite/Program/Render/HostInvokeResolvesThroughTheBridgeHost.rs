//! # Test::Rewrite::Program::Render::HostInvokeResolvesThroughTheBridgeHost: the host invoke placeholder resolves to the bridge-installed host seam, not a hardcoded Tauri global

/// The host invoke placeholder resolves to the bridge-installed host seam, not
/// a hardcoded Tauri global.
#[test]
pub fn Fn() {
	let Expr = Rewrite::Shapes::Program::Render::Host_Invoke_Expression::Fn();

	assert!(
		Expr.contains("__LAND_HOST__"),
		"the host invoke expression names the bridge host: {Expr}"
	);

	assert!(
		!Expr.contains("__TAURI"),
		"the host invoke expression must not hardcode a Tauri global: {Expr}"
	);

	let Out = Rewrite::Shapes::Program::Render::Render_Program::Fn(
		"const HostInvoke = () => __LAND_HOST_INVOKE__;",
		"",
		&[],
	);

	assert!(Out.contains("__LAND_HOST__"));

	assert!(!Out.contains("__LAND_HOST_INVOKE__"));
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
