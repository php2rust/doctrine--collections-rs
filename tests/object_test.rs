//! A collection as a PHP object: the calls of its methods by name.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{Value, php_array};
use php2rs_doctrine_collections::object::{ArrayCollectionObject, METHODS, MethodCall};

fn call(collection: &Value, name: &str, arguments: &[Value]) -> Value {
    let object = collection.as_object().unwrap();
    object.call_method(name, arguments).unwrap().unwrap()
}

#[test]
fn methods_by_name() {
    let collection = ArrayCollectionObject::value(php_array!["a" => 1, "b" => 2]);
    for (name, arguments, expected) in [
        ("first", vec![], Value::from(1)),
        ("next", vec![], Value::from(2)),
        ("key", vec![], Value::from("b")),
        ("last", vec![], Value::from(2)),
        ("COUNT", vec![], Value::from(2)),
        ("isEmpty", vec![], Value::from(false)),
        ("get", vec![Value::from("a")], Value::from(1)),
        ("get", vec![Value::from("c")], Value::Null),
        ("containsKey", vec![Value::from("a")], Value::from(true)),
        ("contains", vec![Value::from("1")], Value::from(false)),
        ("indexOf", vec![Value::from(2)], Value::from("b")),
        ("indexOf", vec![Value::from(3)], Value::from(false)),
        ("add", vec![Value::from(3)], Value::Null),
        ("set", vec![Value::from("a"), Value::from(4)], Value::Null),
        ("removeElement", vec![Value::from(2)], Value::from(true)),
        ("getKeys", vec![], Value::from(php_array!["a", 0])),
        ("getValues", vec![], Value::from(php_array![4, 3])),
        ("slice", vec![Value::from(1)], Value::from(php_array![3])),
        ("remove", vec![Value::from(false)], Value::from(3)),
        ("toArray", vec![], Value::from(php_array!["a" => 4])),
        ("clear", vec![], Value::Null),
        ("first", vec![], Value::from(false)),
        ("key", vec![], Value::Null),
    ] {
        assert_eq!(expected, call(&collection, name, &arguments), "{name}()");
    }
}

#[test]
fn every_listed_method_has_a_call() {
    let arguments = [Value::from(0), Value::from(0)];
    for name in METHODS {
        assert!(matches!(
            MethodCall::new("C", name, &arguments),
            Some(Ok(_))
        ));
    }
    assert!(MethodCall::new("C", "matching", &arguments).is_none());
}

#[test]
fn errors_of_the_arguments() {
    let collection = ArrayCollectionObject::new(php_array![]);
    for (name, arguments, class, message) in [
        (
            "get",
            vec![],
            "ArgumentCountError",
            "Too few arguments to function Doctrine\\Common\\Collections\\ArrayCollection::get(), 0 passed and exactly 1 expected",
        ),
        (
            "remove",
            vec![Value::Null],
            "TypeError",
            "Doctrine\\Common\\Collections\\ArrayCollection::remove(): Argument #1 ($key) must be of type string|int, null given",
        ),
    ] {
        let object = Value::Object(collection.clone());
        let result = object.as_object().unwrap().call_method(name, &arguments);
        let error = result.unwrap().unwrap_err();
        assert_eq!(
            (class, message),
            (&*error.class, error.message.to_string_lossy().as_ref())
        );
    }
}
