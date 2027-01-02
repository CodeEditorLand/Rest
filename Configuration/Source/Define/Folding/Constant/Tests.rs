//! # Define::Folding::Constant::Tests: constant folding tests: numeric, bitwise, relational, typeof and equality rules render valid JavaScript

use Syntactic::TypeScript::Oxc::Syntax::operator::{
	BinaryOperator,
	UnaryOperator,
};

use super::{Binary, Unary};
use crate::Define::Folding::Const::FoldingConst as Const;

fn Number(Value: f64) -> Const { Const::Number(Value) }

fn Text(Value: &str) -> Const { Const::Text(Value.to_string()) }

#[test]
fn numeric_arithmetic_folds() {
	assert_eq!(
		Binary(BinaryOperator::Multiplication, &Number(6.0), &Number(7.0)),
		Some(Number(42.0))
	);

	assert_eq!(
		Binary(BinaryOperator::Division, &Number(7.0), &Number(2.0)),
		Some(Number(3.5))
	);

	assert_eq!(
		Binary(BinaryOperator::Remainder, &Number(7.0), &Number(3.0)),
		Some(Number(1.0))
	);

	assert_eq!(
		Binary(BinaryOperator::Exponential, &Number(2.0), &Number(10.0)),
		Some(Number(1024.0))
	);

	assert_eq!(
		Binary(BinaryOperator::Subtraction, &Number(2.0), &Number(5.0)),
		Some(Number(-3.0))
	);
}

#[test]
fn non_finite_arithmetic_is_not_folded() {
	assert_eq!(
		Binary(BinaryOperator::Division, &Number(1.0), &Number(0.0)),
		None
	);

	assert_eq!(
		Binary(BinaryOperator::Remainder, &Number(1.0), &Number(0.0)),
		None
	);

	assert_eq!(
		Binary(BinaryOperator::Exponential, &Number(-1.0), &Number(0.5)),
		None
	);

	assert_eq!(
		Binary(BinaryOperator::Multiplication, &Number(1e308), &Number(1e308)),
		None
	);
}

#[test]
fn relational_operators_fold_numbers_and_utf16_strings() {
	for (Operator, Expected) in [
		(BinaryOperator::LessThan, true),
		(BinaryOperator::LessEqualThan, true),
		(BinaryOperator::GreaterThan, false),
		(BinaryOperator::GreaterEqualThan, false),
	] {
		assert_eq!(
			Binary(Operator, &Number(2.0), &Number(3.0)),
			Some(Const::Bool(Expected)),
			"numeric {Operator:?}"
		);
	}

	assert_eq!(
		Binary(BinaryOperator::LessThan, &Text("a"), &Text("b")),
		Some(Const::Bool(true))
	);

	// JavaScript compares strings lexicographically: "10" sorts before "2".
	assert_eq!(
		Binary(BinaryOperator::LessThan, &Text("10"), &Text("2")),
		Some(Const::Bool(true))
	);

	assert_eq!(
		Binary(BinaryOperator::GreaterEqualThan, &Text("b"), &Text("b")),
		Some(Const::Bool(true))
	);
}

#[test]
fn bitwise_operators_use_javascript_int32_semantics() {
	assert_eq!(
		Binary(BinaryOperator::BitwiseAnd, &Number(5.0), &Number(3.0)),
		Some(Number(1.0))
	);

	assert_eq!(
		Binary(BinaryOperator::BitwiseOR, &Number(5.0), &Number(2.0)),
		Some(Number(7.0))
	);

	assert_eq!(
		Binary(BinaryOperator::BitwiseXOR, &Number(5.0), &Number(1.0)),
		Some(Number(4.0))
	);

	assert_eq!(
		Binary(BinaryOperator::ShiftLeft, &Number(1.0), &Number(31.0)),
		Some(Number(-2147483648.0))
	);

	assert_eq!(
		Binary(BinaryOperator::ShiftRight, &Number(-1.0), &Number(1.0)),
		Some(Number(-1.0))
	);

	assert_eq!(
		Binary(BinaryOperator::ShiftRightZeroFill, &Number(-1.0), &Number(0.0)),
		Some(Number(4294967295.0))
	);

	assert_eq!(
		Binary(BinaryOperator::ShiftRightZeroFill, &Number(-1.0), &Number(1.0)),
		Some(Number(2147483647.0))
	);

	assert_eq!(
		Unary(UnaryOperator::BitwiseNot, Number(0.0)),
		Some(Number(-1.0))
	);

	assert_eq!(
		Binary(BinaryOperator::BitwiseAnd, &Number(4294967297.0), &Number(1.0)),
		Some(Number(1.0))
	);
}

#[test]
fn typeof_folds_to_the_javascript_type_name() {
	for (Value, Expected) in [
		(Const::Bool(true), "boolean"),
		(Number(1.0), "number"),
		(Text("x"), "string"),
		(Const::Null, "object"),
		(Const::Undefined, "undefined"),
	] {
		assert_eq!(
			Unary(UnaryOperator::Typeof, Value),
			Some(Text(Expected)),
			"typeof {Expected}"
		);
	}
}

#[test]
fn loose_equality_is_conservative_across_kinds() {
	assert_eq!(
		Binary(BinaryOperator::Equality, &Number(1.0), &Text("1")),
		None
	);

	assert_eq!(
		Binary(BinaryOperator::Equality, &Const::Null, &Const::Undefined),
		Some(Const::Bool(true))
	);

	assert_eq!(
		Binary(BinaryOperator::Inequality, &Const::Null, &Const::Undefined),
		Some(Const::Bool(false))
	);

	assert_eq!(
		Binary(BinaryOperator::StrictEquality, &Number(1.0), &Text("1")),
		Some(Const::Bool(false))
	);

	assert_eq!(
		Binary(BinaryOperator::Equality, &Text("a"), &Text("a")),
		Some(Const::Bool(true))
	);
}

#[test]
fn number_literals_render_as_valid_javascript() {
	assert_eq!(Number(42.0).Text(), "42");

	assert_eq!(Number(-0.0).Text(), "-0");

	assert_eq!(Number(f64::NAN).Text(), "NaN");

	assert_eq!(Number(f64::INFINITY).Text(), "Infinity");

	assert_eq!(Number(f64::NEG_INFINITY).Text(), "-Infinity");

	assert_eq!(Text("a\nb").Text(), "\"a\\nb\"");
}
