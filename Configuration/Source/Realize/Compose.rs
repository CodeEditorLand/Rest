//! # Realize::Compose: the additive operations, applied in one sequence over one text

/// The additive operations, applied in one sequence over one text.
pub(super) fn Fn(Module: &str, Text: &str, Context: &Context) -> Outcome {
	let mut Current: std::borrow::Cow<'_, str> =
		std::borrow::Cow::Borrowed(Text);

	let mut Applied = false;

	let mut Satisfied = false;

	let mut Refused: Vec<String> = Vec::new();

	match Configure::Selected::Fn(Context.Configure, Module, &Current) {
		Ok(Some(Each)) => {
			Current = std::borrow::Cow::Owned(Each);

			Applied = true;
		},

		Ok(None) => {
			match Current.contains(Configure::EditContext::Marker::Const) {
				true => {
					Satisfied = true;
				},

				false => {},
			}
		},

		Err(Each) => {
			Refused.push(Each.join("; "));
		},
	}

	// Apply the caller's `(source, export) -> literal` rules: substitute
	// matching reads and fold the constant-tested branches. A module no rule
	// names is left untouched (`Ok(None)`).
	match Define::Fn::Fn(&Current, Module, Context.Defines) {
		Ok(Some(Each)) => {
			Current = std::borrow::Cow::Owned(Each);

			Applied = true;
		},

		Ok(None) => {},

		Err(Each) => {
			Refused.push(Each.join("; "));
		},
	}

	if Module.ends_with("iconsStyleSheet.js")
		|| Module.ends_with("fileIconThemeData.js")
	{
		State(
			Rewrite::Resource::Icon::Fn(&Current, Module),
			Some("the stylesheet join expression was not found"),
			&mut Current,
			&mut Applied,
			&mut Satisfied,
			&mut Refused,
		);
	}

	if Module.ends_with("workbench/contrib/output/browser/outputServices.js") {
		State(
			Rewrite::Resource::OutputFolder::Fn(&Current),
			Some("the output folder promise shape was not found"),
			&mut Current,
			&mut Applied,
			&mut Satisfied,
			&mut Refused,
		);
	}

	if Module.ends_with("code/browser/workbench/workbench.js") {
		match Rewrite::Resource::SecretStorage::Fn(&Current, Module) {
			Ok(Outcome) => {
				State(
					Outcome,
					None,
					&mut Current,
					&mut Applied,
					&mut Satisfied,
					&mut Refused,
				)
			},

			Err(Errors) => Refused.push(Errors.join("; ")),
		}
	}

	if Module.ends_with(
		"editor/browser/controller/editContext/textArea/textAreaEditContextInput.js",
	) {
		State(
			Rewrite::Resource::TextAreaFocus::Fn(&Current),
			Some("the textarea isFocused method was not found"),
			&mut Current,
			&mut Applied,
			&mut Satisfied,
			&mut Refused,
		);
	}

	if let Some(Effect) = Rewrite::Shapes::Program::Apply::Apply::Fn(
		Module,
		&Current,
		Context.Drag,
	) {
		match Effect {
			Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum::Rewritten(
				Each,
			) => {
				Current = std::borrow::Cow::Owned(Each);

				Applied = true;
			},

			Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum::Satisfied => {
				Satisfied = true;
			},

			Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum::Refused(
				Reason,
			) => {
				Refused.push(Reason);
			},
		}
	}

	if let Some(Effect) = Rewrite::Shapes::Payload::Apply::Apply::Fn(
		Module,
		&Current,
		Context.Skip,
		Context.SkipUI,
	) {
		match Effect {
			Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum::Rewritten(
				Each,
			) => {
				Current = std::borrow::Cow::Owned(Each);

				Applied = true;
			},

			Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum::Satisfied => {
				Satisfied = true;
			},

			Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum::Refused(
				Reason,
			) => {
				Refused.push(Reason);
			},
		}
	}

	if !Context.Skip {
		if let Some(Effect) =
			Rewrite::Shapes::Webview::Apply::Apply::Fn(Module, &Current)
		{
			match Effect {
				Rewrite::Shapes::Webview::Contract::Effect::ContractEffectEnumType::Rewritten(
					Each,
				) => {
					Current = std::borrow::Cow::Owned(Each);

					Applied = true;
				},

				Rewrite::Shapes::Webview::Contract::Effect::ContractEffectEnumType::Satisfied => {
					Satisfied = true;
				},

				Rewrite::Shapes::Webview::Contract::Effect::ContractEffectEnumType::Refused(
					Reason,
				) => {
					Refused.push(Reason);
				},
			}
		}

		if let Some(Next) = Rewrite::Shapes::Product::Apply::Fn(&Current) {
			Current = std::borrow::Cow::Owned(Next);

			Applied = true;
		}

		if let Some(Effect) =
			Rewrite::Shapes::Terminal::Apply::Fn(Module, &Current)
		{
			match Effect {
				Rewrite::Shapes::Terminal::Effect::TerminalEffectEnum::Rewritten(Each) => {
					Current = std::borrow::Cow::Owned(Each);

					Applied = true;
				},

				Rewrite::Shapes::Terminal::Effect::TerminalEffectEnum::Satisfied => {
					Satisfied = true;
				},

				Rewrite::Shapes::Terminal::Effect::TerminalEffectEnum::Refused(Reason) => {
					Refused.push(Reason);
				},
			}
		}

		if Expose::Patch::Owns::Fn(Module) {
			match Expose::Patch::Fn::Fn(&Current, Module) {
				Expose::Patch::Outcome::PatchOutcomeEnum::Rewritten(Each) => {
					Current = std::borrow::Cow::Owned(Each);

					Applied = true;
				},

				Expose::Patch::Outcome::PatchOutcomeEnum::Unchanged => {
					Satisfied = true;
				},
			}
		}
	}

	if Context.Bundled {
		// Rolldown no longer bundles CSS. Inline each stylesheet into the
		// module as a `<style>` insertion, reading it relative to the compiled
		// module path, so the bundle graph contains JavaScript only.
		let ModulePath = std::path::Path::new(Module);

		let BaseDir =
			ModulePath.parent().unwrap_or_else(|| std::path::Path::new(""));

		match Strip::CSSInline::Fn(
			&Current,
			Module,
			&(|Source: &str| -> Option<String> {
				Hosted::Scan::File::Text(&BaseDir.join(Source))
					.ok()
					.map(|Text| Text.to_string())
			}),
		) {
			Ok(Some(Each)) => {
				Current = std::borrow::Cow::Owned(Each);

				Applied = true;
			},

			Ok(None) => {},

			Err(Each) => {
				Refused.push(Each.join("; "));
			},
		}
	} else {
		match Strip::CSS::Fn(&Current, Module) {
			Ok(Some(Each)) => {
				Current = std::borrow::Cow::Owned(Each);

				Applied = true;
			},

			Ok(None) => {},

			Err(Each) => {
				Refused.push(Each.join("; "));
			},
		}
	}

	match Strip::SourceMap::Fn(&Current, Context.MapExists) {
		Some(Each) => {
			Current = std::borrow::Cow::Owned(Each);

			Applied = true;
		},

		None => {},
	}

	match Replace::Literal::Fn::Fn(
		&Current,
		&Replace::Package::NodeModules::Fn(),
		Some(Replace::Package::NodeModulesMarker::Const),
	) {
		Replace::Literal::Outcome::LiteralOutcomeEnum::Changed {
			Text: Each,
			..
		} => {
			Current = std::borrow::Cow::Owned(Each);

			Applied = true;
		},

		Replace::Literal::Outcome::LiteralOutcomeEnum::Unchanged => {
			Satisfied = true;
		},

		Replace::Literal::Outcome::LiteralOutcomeEnum::Absent(_) => {},
	}

	if Current.contains("static {") {
		match StaticBlock::Fn::Fn(&Current) {
			Ok(StaticBlock::Outcome::StaticBlockOutcomeEnum::Rewritten(
				Each,
			)) => {
				Current = std::borrow::Cow::Owned(Each);

				Applied = true;
			},

			Ok(
				StaticBlock::Outcome::StaticBlockOutcomeEnum::AlreadyPresent,
			) => {
				Satisfied = true;
			},

			Ok(StaticBlock::Outcome::StaticBlockOutcomeEnum::Absent) => {},

			Err(Each) => {
				Refused.push(Each.join("; "));
			},
		}
	}

	if Current.contains("WorkerMain")
		|| Current.contains("workerMain")
		|| Current.contains("Iframe.html")
	{
		match Rewrite::Resource::Worker::Fn(&Current, Module) {
			Ok(Outcome) => {
				State(
					Outcome,
					None,
					&mut Current,
					&mut Applied,
					&mut Satisfied,
					&mut Refused,
				);
			},

			Err(Each) => {
				Refused.push(Each.join("; "));
			},
		}
	}

	match Applied {
		// Keep the text earlier passes produced even when a later pass refused:
		// a refusal is per operation, not fatal to the whole module.
		true => Outcome::Realized(Current.into_owned()),

		false => {
			match Refused.is_empty() {
				false => Outcome::Refused(Refused.join("; ")),

				true => {
					match Satisfied {
						true => Outcome::Unchanged,

						false => Outcome::NotOwned,
					}
				},
			}
		},
	}
}

use crate::{Configure, Define, Expose, Replace, Rewrite, StaticBlock, Strip};
use super::{
	Context::RealizeContextRow as Context,
	Outcome::RealizeOutcomeEnum as Outcome,
	State::Fn as State,
};
