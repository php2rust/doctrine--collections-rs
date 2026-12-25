//! Port of tests/DerivedCollectionTest.php (and its
//! DerivedArrayCollection.php fixture) at doctrine/collections
//! 9cc6668eac8bea1b5f2f3d35e73b0e9370836d0c. The `assertInstanceOf`
//! checks are the result types.
//!
//! Upstream: doctrine/collections tests/DerivedCollectionTest.php tests/DerivedArrayCollection.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_doctrine_collections::{ArrayCollection, ArrayCollectionClass, Criteria};

/// `DerivedArrayCollection`: a constructor that takes a `stdClass`
/// first, which `createFrom()` passes on.
#[derive(Debug, Clone)]
struct Derived {
    foo: Value,
}

impl ArrayCollectionClass for Derived {}

type DerivedArrayCollection = ArrayCollection<Derived>;

#[test]
fn testDerivedClassCreation() {
    let collection = DerivedArrayCollection::with_class(
        Derived {
            foo: StdClass::object(PhpArray::new()),
        },
        PhpArray::new(),
    );
    let closure = |_: &Value| Value::Bool(false);

    let mapped: DerivedArrayCollection = collection.map(closure);
    let filtered: DerivedArrayCollection = collection.filter(|v, _| closure(v).is_truthy());
    let (matches, no_matches): (DerivedArrayCollection, DerivedArrayCollection) =
        collection.partition(|_, v| closure(v).is_truthy());
    let selected: DerivedArrayCollection = collection.matching(&Criteria::create()).unwrap();

    for derived in [&mapped, &filtered, &matches, &no_matches, &selected] {
        assert!(derived.class().foo.identical(&collection.class().foo));
    }
}
