# Differences from PHP

This is the complete list of the known differences between `php2rs-doctrine-collections` and
`doctrine/collections` 3.1.1. Each one has its reason, and the test that fixes the behaviour
of the port. "Types" in the last column means that the compiler enforces it.

Review: tests and source compared with the PHP source on 2026-12-24
(`parity/ported-test-audit.tsv`). Approved by the owner on 2026-12-25.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | Elements and keys have any PHP type. Methods throw. | Elements are `php_value::Value` under `php_value::Key`. The methods of the interfaces return `Result`, and take `&mut self`, because a lazy collection initializes itself on any call. | Rust has no exceptions, and a change needs `&mut`. | `abstract_lazy_collection_test.rs` |
| 2 | The closure given to `map()`, `filter()`, `exists()` and the like can throw. | These methods take a closure that returns a plain value. For a closure that can throw, use `try_map()`, `try_filter()`, `try_exists()` and the like of `ReadableCollection`: the error ends the loop and goes to the caller, as in PHP. | Most closures cannot fail, and stay simple. | `closure_errors_test.rs` |
| 3 | A new collection keeps the internal pointer of the given array. | The pointer of a new collection is at the first element. | A `PhpArray` has no internal pointer. | `collections_vectors.rs::internal_pointer` |
| 4 | When the pointer is past the end and an element is added, the pointer can reach it or not. This depends on the memory layout of the array. | The pointer reaches the first added element. | A `PhpArray` does not have that layout. PHP does not document it. 35 of 1,837 recorded answers differed after such a call. | `collections_vectors.rs::internal_pointer` |
| 5 | `matching()` sorts with the algorithm of PHP. For values that are equal but not identical, such as `1` and `"1"`, or `null` and `false`, the order depends on it. | It is a stable merge sort. The order can differ for such values only. | `sortByField()` gives no consistent order for them. | `collections_vectors.rs::sorting` |
| 6 | The `TypeError` for a wrong argument ends with `, called in <file> on line <line>`. | The message stops before that part. | There is no PHP file. | `collections_vectors.rs::field_values`, `collections_vectors.rs::composite_expressions` |
| 7 | `getObjectFieldValue()` reads private and hooked properties by reflection. | The class registers them once with `register_raw_properties()`. Without it, only the public properties are read. | Rust has no reflection. | `closure_expression_visitor_test.rs::testGetObjectFieldValueAccessingRawValue` |
| 8 | A typed property without a value gives an `Error`. | It gives the `RuntimeException` that the field does not exist, unless the registered class returns the `Error`. | The list of public properties of an object does not show such a property. | `closure_expression_visitor_test.rs::testGetObjectFieldValueNonexistentFieldAccessingRawValue` |
| 9 | A `Value` criteria can name a function or a static method, such as `is_numeric`. | The port gives the `TypeError` of PHP for an unknown function or class. Use a closure. | Rust functions cannot be found by name. | `collections_vectors.rs::callable_criteria` |
| 10 | `andX("foo")` gives a `TypeError`, and `new CompositeExpression("AND", ["foo"])` a `RuntimeException`. | Neither call can be written. | The Rust compiler checks the type. | Types |
| 11 | A field name such as `"1"` in `orderBy()` becomes an `int` key, and `matching()` then gives a `TypeError`. | The name stays a string, and the sort works. | The orderings are a list of names, not a PHP array. | `collections_vectors.rs::a_numeric_field_name_sorts` |
| 12 | `__toString()` ends with the object id. PHP uses the number of a deleted object again. | The number is a counter, and is never used again. | Rust has no object numbers. | `collections_vectors.rs::messages` |
| 13 | Optional arguments that are deprecated trigger a deprecation when they are given. | They are in separate methods, such as `Criteria::create_legacy()`. | Rust has no optional arguments. | `criteria_test.rs::testCreateLegacy` |
| 14 | PHP serializes a collection object. | The program serializes `to_array()`, and builds the collection again. | `php_value::serialize` takes values, and a collection is not a `php_value` object. | `array_collection_test.rs::testUnserializeEmptyArrayCollection` |
| 15 | An extending class overrides `createFrom()`. | `ArrayCollection<C>` holds the additional data in `C`, which each new collection gets as a clone. | Rust has no inheritance. | `derived_collection_test.rs::testDerivedClassCreation` |
