//! A collection as a PHP object: the calls of its methods by name.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::constants::Registry;
use php2rs_compatibility_tools::value::object::Closure;
use php2rs_compatibility_tools::value::serialize::{Classes, Unserializer, serialize};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value, ops, php_array};
use php2rs_doctrine_collections::object::{
    ArrayCollectionObject, METHODS, MethodCall, declare_unserialize,
};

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
    let closure = [Closure::throwing_object(|_| Ok(Value::Null))];
    for name in METHODS {
        let arguments = match name {
            "exists" | "filter" | "findFirst" | "forAll" | "map" | "partition" | "reduce" => {
                &closure[..]
            }
            _ => &arguments[..],
        };
        assert!(matches!(MethodCall::new("C", name, arguments), Some(Ok(_))));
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

/// The elements of the collections in a result.
fn elements(value: &Value) -> Value {
    match value {
        Value::Object(_) => call(value, "toArray", &[]),
        Value::Array(list) => PhpArray::list(list.values().map(elements)).into(),
        value => value.clone(),
    }
}

/// The results are from PHP 8.5 with doctrine/collections 2.6.0.
#[test]
fn methods_with_a_closure() {
    let collection = ArrayCollectionObject::value(php_array!["a" => 1, "b" => 2, "c" => 3]);
    // `fn ($a, $b = null) => is_int($a) ? $a % 2 : $b % 2`: the element is the
    // first argument of `filter()` and the second one of the others.
    let odd = || {
        Closure::throwing_object(|arguments| {
            let number = match &arguments[0] {
                number @ Value::Int(_) => number,
                _ => &arguments[1],
            };
            ops::modulo(number, &Value::from(2))
        })
    };
    let times_ten = Closure::throwing_object(|arguments| ops::mul(&arguments[0], &Value::from(10)));
    let sum = || Closure::throwing_object(|arguments| ops::add(&arguments[0], &arguments[1]));
    let parts = php_array![php_array!["a" => 1, "c" => 3], php_array!["b" => 2]];
    for (name, arguments, expected) in [
        (
            "filter",
            vec![odd()],
            Value::from(php_array!["a" => 1, "c" => 3]),
        ),
        ("exists", vec![odd()], Value::from(true)),
        ("forAll", vec![odd()], Value::from(false)),
        ("findFirst", vec![odd()], Value::from(1)),
        ("partition", vec![odd()], Value::from(parts)),
        (
            "map",
            vec![times_ten],
            Value::from(php_array!["a" => 10, "b" => 20, "c" => 30]),
        ),
        ("reduce", vec![sum()], Value::from(6)),
        ("reduce", vec![sum(), Value::from(5)], Value::from(11)),
    ] {
        let result = call(&collection, name, &arguments);
        assert_eq!(expected, elements(&result), "{name}()");
    }
}

/// PHP runs the closure over a copy of the elements.
#[test]
fn a_closure_can_change_the_collection() {
    let collection = ArrayCollectionObject::value(php_array![1, 2, 3]);
    let shared = collection.clone();
    let filter = Closure::throwing_object(move |arguments| {
        call(&shared, "removeElement", &arguments[..1]);
        Ok(Value::from(ops::less(&Value::from(1), &arguments[0])))
    });
    let result = call(&collection, "filter", &[filter]);
    assert_eq!(Value::from(php_array![1 => 2, 2 => 3]), elements(&result));
    assert_eq!(Value::from(php_array![]), elements(&collection));
}

#[test]
fn errors_of_the_closures() {
    let collection = ArrayCollectionObject::new(php_array![1]);
    let throwing = Closure::throwing_object(|_| Err(Thrown::new("LogicException", "no", 0)));
    for (name, arguments, class, message) in [
        (
            "filter",
            vec![],
            "ArgumentCountError",
            "Too few arguments to function Doctrine\\Common\\Collections\\ArrayCollection::filter(), 0 passed and exactly 1 expected",
        ),
        (
            "filter",
            vec![Value::from("strlen")],
            "TypeError",
            "Doctrine\\Common\\Collections\\ArrayCollection::filter(): Argument #1 ($p) must be of type Closure, string given",
        ),
        (
            "map",
            vec![Value::Null],
            "TypeError",
            "Doctrine\\Common\\Collections\\ArrayCollection::map(): Argument #1 ($func) must be of type Closure, null given",
        ),
        ("filter", vec![throwing], "LogicException", "no"),
    ] {
        let error = collection
            .call_method(name, &arguments)
            .unwrap()
            .unwrap_err();
        assert_eq!(
            (class, message),
            (&*error.class, &*error.message.to_string())
        );
    }
}

/// `serialize()` and `unserialize()` of a collection, as PHP 8.5 writes it.
#[test]
fn serialized_data() {
    let collection = ArrayCollectionObject::value(php_array!["a" => 1, 0 => "two"]);
    let data = serialize(&collection);
    assert_eq!(
        data.to_string().replace('\0', "~"),
        r#"O:43:"Doctrine\Common\Collections\ArrayCollection":1:{s:53:"~Doctrine\Common\Collections\ArrayCollection~elements";a:2:{s:1:"a";i:1;i:0;s:3:"two";}}"#
    );

    declare_unserialize();
    let (classes, constants) = (Classes::new(), Registry::default());
    let value = Unserializer::new(&classes, &constants)
        .allow_all()
        .unserialize(data.as_bytes())
        .unwrap()
        .unwrap();
    assert_eq!(
        call(&value, "toArray", &[]),
        Value::from(php_array!["a" => 1, 0 => "two"])
    );
}
