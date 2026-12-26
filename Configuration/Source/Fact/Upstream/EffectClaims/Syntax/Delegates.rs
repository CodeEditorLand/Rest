//! # Fact::Upstream::EffectClaims::Delegates: whether a block calls the generated module
//!
//! ## Contract
//!
//! - `Fn(&syn::Block) -> bool`: `true` when the block contains an expression
//!   path with a segment named `EffectClaims`.
//! - `MUST` walk every nested expression of the block (mechanism: `syn` visitor
//!   with `visit_block`).
//!
//! ## Limits
//!
//! - Matches the segment name only; a local item named `EffectClaims` also
//!   counts.
//! - Does not resolve imports: a renamed path is not recognised.

/// Whether a block calls into the generated `EffectClaims` module.
pub fn Fn(Block:&syn::Block) -> bool {

	struct Seek {
		/// True once a path naming `EffectClaims` is seen.
		Found:bool,
	}

	impl<'ast> syn::visit::Visit<'ast> for Seek {
		/// Mark a path that names the generated module.
		fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
			if Node
				.path
				.segments
				.iter()
				.any(|Each| Each.ident == "EffectClaims")

			{
				self.Found = true;
			}

			syn::visit::visit_expr_path(self, Node);
		}
	}

	let mut Visitor = Seek { Found:false };

	syn::visit::Visit::visit_block(&mut Visitor, Block);

	Visitor.Found
}
