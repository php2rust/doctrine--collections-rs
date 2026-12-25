//! Port of tests/ArrayCollectionTest.php (with the ArrayCollectionTestCase
//! tests it inherits) at doctrine/collections
//! 9cc6668eac8bea1b5f2f3d35e73b0e9370836d0c. Names and assertions are
//! PHPUnit's; the data providers are written in place.
//!
//! Upstream: doctrine/collections tests/ArrayCollectionTest.php

use common::array_collection_test_case;
use php2rs_compatibility_tools::value::constants::Registry;
use php2rs_compatibility_tools::value::serialize::{Classes, serialize, unserialize};
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_doctrine_collections::{ArrayCollection, Collection};

use crate::common;

/// `buildCollection($elements)`.
fn build_collection(elements: PhpArray) -> Box<dyn Collection> {
    Box::new(ArrayCollection::new(elements))
}

// The tests of `ArrayCollectionTestCase`.

#[test]
fn testToArray() {
    array_collection_test_case::testToArray(build_collection);
}

#[test]
fn testFirst() {
    array_collection_test_case::testFirst(build_collection);
}

#[test]
fn testLast() {
    array_collection_test_case::testLast(build_collection);
}

#[test]
fn testKey() {
    array_collection_test_case::testKey(build_collection);
}

#[test]
fn testNext() {
    array_collection_test_case::testNext(build_collection);
}

#[test]
fn testCurrent() {
    array_collection_test_case::testCurrent(build_collection);
}

#[test]
fn testGetKeys() {
    array_collection_test_case::testGetKeys(build_collection);
}

#[test]
fn testGetValues() {
    array_collection_test_case::testGetValues(build_collection);
}

#[test]
fn testCount() {
    array_collection_test_case::testCount(build_collection);
}

#[test]
fn testIterator() {
    array_collection_test_case::testIterator(build_collection);
}

#[test]
fn testRemove() {
    array_collection_test_case::testRemove(build_collection);
}

#[test]
fn testRemoveElement() {
    array_collection_test_case::testRemoveElement(build_collection);
}

#[test]
fn testContainsKey() {
    array_collection_test_case::testContainsKey(build_collection);
}

#[test]
fn testEmpty() {
    array_collection_test_case::testEmpty(build_collection);
}

#[test]
fn testContains() {
    array_collection_test_case::testContains(build_collection);
}

#[test]
fn testExists() {
    array_collection_test_case::testExists(build_collection);
}

#[test]
fn testFindFirst() {
    array_collection_test_case::testFindFirst(build_collection);
}

#[test]
fn testFindFirstNotFound() {
    array_collection_test_case::testFindFirstNotFound(build_collection);
}

#[test]
fn testIndexOf() {
    array_collection_test_case::testIndexOf(build_collection);
}

#[test]
fn testGet() {
    array_collection_test_case::testGet(build_collection);
}

#[test]
fn testMatchingWithSortingPreserveKeys() {
    array_collection_test_case::testMatchingWithSortingPreserveKeys(build_collection);
}

#[test]
fn testLegacyMatchingWithSortingPreserveKeys() {
    array_collection_test_case::testLegacyMatchingWithSortingPreserveKeys(build_collection);
}

#[test]
fn testMatchingWithSlicingPreserveKeys() {
    array_collection_test_case::testMatchingWithSlicingPreserveKeys(build_collection);
}

#[test]
fn testMultiColumnSortAppliesAllSorts() {
    array_collection_test_case::testMultiColumnSortAppliesAllSorts(build_collection);
}

/// `SerializableArrayCollection`: `__serialize()` is `toArray()`,
/// `__unserialize($data)` `set()`s each pair on an object built without
/// its constructor (so with no elements).
#[test]
fn testUnserializeEmptyArrayCollection() {
    let collection = ArrayCollection::default();
    let serialize_collection = serialize(&Value::Array(collection.to_array()));
    let data = unserialize(
        serialize_collection.as_bytes(),
        &Classes::new(),
        &Registry::default(),
    )
    .unwrap();
    let mut unserialize_collection = ArrayCollection::default();
    for (key, value) in data.as_array().unwrap().iter() {
        unserialize_collection.set(key.clone(), value.clone());
    }

    let values = unserialize_collection.get_values();
    assert_eq!(0, values.len());
}
