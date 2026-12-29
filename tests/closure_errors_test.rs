//! The methods with a closure that can throw: as in PHP, the exception ends
//! the loop and goes to the caller.
//!
//! Upstream: none

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_doctrine_collections::{ArrayCollection, ReadableCollection};

fn collection() -> ArrayCollection {
    ArrayCollection::new(php_array!["a" => 1, "b" => 2, "c" => 3, "d" => 4])
}

/// What a call gives whose closure throws at the element `2`, and how often
/// it called the closure.
fn throwing<T>(
    call: impl FnOnce(
        &mut ArrayCollection,
        &mut dyn FnMut(&Value) -> Result<(), Thrown>,
    ) -> Result<T, Thrown>,
) -> (Option<String>, u32) {
    let mut calls = 0;
    let result = call(&mut collection(), &mut |element| {
        calls += 1;
        if *element == Value::Int(2) {
            return Err(Thrown::new("LogicException", "no", 0));
        }
        Ok(())
    });
    (result.err().map(|e| e.message.to_string()), calls)
}

#[test]
fn an_exception_ends_the_loop() {
    let expected = (Some("no".to_owned()), 2);
    let mut results = vec![
        throwing(|c, f| c.try_exists(&mut |_, v| f(v).map(|()| false))),
        throwing(|c, f| c.try_for_all(&mut |_, v| f(v).map(|()| true))),
    ];
    results.push(throwing(|c, f| {
        c.try_filter(&mut |v, _| f(v).map(|()| true))
    }));
    results.push(throwing(|c, f| {
        c.try_map(&mut |v| f(v).map(|()| Value::Null))
    }));
    results.push(throwing(|c, f| {
        c.try_partition(&mut |_, v| f(v).map(|()| true))
    }));
    results.push(throwing(|c, f| {
        c.try_find_first(&mut |_, v| f(v).map(|()| false))
    }));
    results.push(throwing(|c, f| {
        c.try_reduce(&mut |_, v| f(v).map(|()| Value::Null), Value::Null)
    }));
    for (i, result) in results.iter().enumerate() {
        assert_eq!(result, &expected, "{i}");
    }
}

#[test]
fn without_an_exception_the_results_are_the_same() {
    let mut c = collection();
    let is_b = |key: &Key| Ok(*key == Key::from("b"));
    let is_big = |value: &Value| Ok(matches!(value, Value::Int(3..)));
    assert!(c.try_exists(&mut |key, _| is_b(key)).unwrap());
    assert!(!c.try_for_all(&mut |key, _| is_b(key)).unwrap());
    assert_eq!(
        c.try_find_first(&mut |key, _| is_b(key)).unwrap(),
        Value::Int(2)
    );
    let array = |c: &mut dyn ReadableCollection| -> PhpArray { c.to_array().unwrap() };
    let mut filtered = c.try_filter(&mut |value, _| is_big(value)).unwrap();
    assert_eq!(array(&mut *filtered), php_array!["c" => 3, "d" => 4]);
    let mut mapped = c
        .try_map(&mut |value| is_big(value).map(Value::Bool))
        .unwrap();
    assert_eq!(
        array(&mut *mapped),
        php_array!["a" => false, "b" => false, "c" => true, "d" => true]
    );
    let (mut big, mut small) = c.try_partition(&mut |_, value| is_big(value)).unwrap();
    assert_eq!(array(&mut *big), php_array!["c" => 3, "d" => 4]);
    assert_eq!(array(&mut *small), php_array!["a" => 1, "b" => 2]);
    let last = c.try_reduce(&mut |_, value| Ok(value.clone()), Value::Null);
    assert_eq!(last.unwrap(), Value::Int(4));
}
