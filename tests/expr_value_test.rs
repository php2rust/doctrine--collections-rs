//! Port of tests/Expr/ValueTest.php at doctrine/collections
//! 9cc6668eac8bea1b5f2f3d35e73b0e9370836d0c. The mocked visitor counts its
//! calls.
//!
//! Upstream: doctrine/collections tests/Expr/ValueTest.php

use php2rs_compatibility_tools::value::Value as PhpValue;
use php2rs_doctrine_collections::expr::{
    Comparison, CompositeExpression, ExpressionVisitor, Value,
};

#[test]
fn testGetter() {
    let value = PhpValue::from("foo");
    let value_expression = Value::new(value.clone());

    let actual_value = value_expression.get_value();

    assert_eq!(&value, actual_value);
}

/// A visitor that counts `walkValue()` calls.
#[derive(Default)]
struct Visitor {
    calls: usize,
}

impl ExpressionVisitor for Visitor {
    type Output = ();

    fn walk_comparison(&mut self, _: &Comparison) {}

    fn walk_value(&mut self, _: &Value) {
        self.calls += 1;
    }

    fn walk_composite_expression(&mut self, _: &CompositeExpression) {}
}

#[test]
fn testVisitor() {
    let mut visitor = Visitor::default();

    let value = "foo";
    let value_expression = Value::new(value);

    value_expression.visit(&mut visitor);
    assert_eq!(1, visitor.calls);
}
