//! # Fact::Upstream::EffectClaimPolicy::Arms: the literal constructor arms of one `CreateEffect`
//!
//! ## Contract
//!
//! - `Fn(&[Stmt]) -> Vec<String>`: the string literals the outer `match
//!   MethodName` of a `CreateEffect` body names, in source order, each once.
//! - Refuses a body without such a match with an empty list.
//!
//! ## Limits
//!
//! - Reads literal patterns only; a guard or binding arm is not an operation.
//!   Does not look into arm bodies.

/// The operation literals one `CreateEffect` body implements.
pub fn Fn(Statements: &[Stmt]) -> Vec<String> {
	let Some(Value) = super::super::Predicate::Find::Fn(Statements) else {
		return Vec::new();
	};

	let mut Operations: Vec<String> = Vec::new();

	for Arm in &Value.arms {
		for Text in super::Pattern::Fn(&Arm.pat) {
			if !Operations.contains(&Text) {
				Operations.push(Text);
			}
		}
	}

	Operations
}

use syn::Stmt;
