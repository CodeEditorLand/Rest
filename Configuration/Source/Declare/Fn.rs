//! # Declare::Fn: emit the declaration closure of the public modules

/// Emit the declaration closure of the public modules into `Out/vs`.
pub fn Fn(Out:&Path, Source:&Path) -> Result<usize, String> {
	let Root = Source.join("vs");

	let mut Inputs:Vec<String> = Vec::new();

	for Each in Modules {
		let File = Root.join(Each);

		if !File.is_file() {
			return Err(format!("Declare_Missing:{}", File.display()));
		}

		Inputs.push(File.to_string_lossy().to_string());
	}

	let System:&'static sys::OsSys = Box::leak(Box::new(sys::new_system()));

	let (Ctx, _Cancel) = Context::background().with_cancel();

	let mut Args:Vec<String> = vec![
		"--ignoreConfig".to_string(),
		"--noCheck".to_string(),
		"--declaration".to_string(),
		"--emitDeclarationOnly".to_string(),
		"--target".to_string(),
		"esnext".to_string(),
		"--module".to_string(),
		"esnext".to_string(),
		"--moduleResolution".to_string(),
		"bundler".to_string(),
		"--skipLibCheck".to_string(),
		"--rootDir".to_string(),
		Root.to_string_lossy().to_string(),
		"--outDir".to_string(),
		Out.join("vs").to_string_lossy().to_string(),
	];

	Args.extend(Inputs);

	let Result = execute::command_line(&Ctx, System, Args);

	tsc::System::flush(System);

	if Result.status != ExitStatus::Success {
		return Err(format!("Declare_Failed:{:?}", Result.status));
	}

	let Count = Count_Dts(&Out.join("vs"));

	if Count == 0 {
		return Err(format!("Declare_Empty:{}", Out.join("vs").display()));
	}

	Ok(Count)
}

use std::path::Path;

use Syntactic::TypeScript::Oxc::Tsrs::Core::context::Context;
use Syntactic::TypeScript::Oxc::Tsrs::Execute::{execute, sys, tsc, tsc::ExitStatus};

use super::{Count_Dts::Fn as Count_Dts, Modules::Const as Modules};
