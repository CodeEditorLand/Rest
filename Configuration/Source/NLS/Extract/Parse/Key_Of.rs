//! # NLS::Extract::Parse::Key_Of: the key of a localization call
//!
//! ## Contract
//!
//! - `Fn(&Argument) -> Option<Key>`: the key of a localization call: a string
//!   literal, or an object literal with a string-literal `key` property (`{
//!   key, comment }`).
//!
//! ## Limits
//!
//! - The comment is kept only when it is an array of string literals; a
//!   non-array comment is omitted.

/// The key of a localization call: a string literal, or an object literal with
/// a string-literal `key` property (`{ key, comment }`).
pub(crate) fn Fn(Argument: &Argument) -> Option<Key> {
	match Argument {
		Argument::StringLiteral(Each) => {
			Each.value.as_str().map(|Each| Key::Name(Each.to_string()))
		},

		Argument::ObjectExpression(Object) => {
			let mut Key_Text: Option<String> = None;

			let mut Comment: Option<Vec<String>> = None;

			for One in &Object.properties {
				let ObjectPropertyKind::ObjectProperty(Prop) = One else {
					continue;
				};

				let Name = match &Prop.key {
					PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

					PropertyKey::StaticStringLiteral(Lit) => {
						match Lit.value.as_str() {
							Some(Each) => Each,

							None => continue,
						}
					},

					_ => continue,
				};

				if Name != "key" {
					match Name {
						"comment" => {
							if let Expression::ArrayExpression(Array) =
								&Prop.value
							{
								let mut Items: Vec<String> = Vec::new();

								let mut Valid = true;

								for Element in &Array.elements {
									match Element {
										ArrayExpressionElement::StringLiteral(
											Lit,
										) => match Lit.value.as_str() {
											Some(Text) => {
												Items.push(
													Text.to_string(),
												);
											},

											None => {
												Valid = false;

												break;
											},
										},

										_ => {
											Valid = false;

											break;
										},
									}
								}

								if Valid {
									Comment = Some(Items);
								}
							}
						},

						_ => {},
					}

					continue;
				}

				if let Expression::StringLiteral(Lit) = &Prop.value {
					Key_Text = Lit.value.as_str().map(|Each| Each.to_string());
				}
			}

			Key_Text.map(|Key| Key::Info { Key, Comment })
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	ArrayExpressionElement,
	Expression,
	ObjectPropertyKind,
	PropertyKey,
};

use super::super::Contract::Key::ContractKeyEnum as Key;
