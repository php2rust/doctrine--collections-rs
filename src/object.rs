//! An `ArrayCollection` as a PHP object that an entity's or a document's
//! property holds (`$this->tags = new ArrayCollection()`): the
//! [`ArrayCollection`] behind a lock, shared like PHP's object.
//!
//! [`MethodCall`] is a call of a `Collection` method by its name, as a
//! template or a form makes it. The collection objects of the ORM and the
//! ODM answer their calls with it too. `matching()` is not among them: Rust
//! code calls it on the collection itself.
//!
//! Upstream: none

use std::any::Any;
use std::slice;
#[expect(
    clippy::disallowed_types,
    reason = "a PHP object is shared by everything that holds it"
)]
use std::sync::Arc;
use std::sync::{Mutex, MutexGuard, PoisonError};

use php2rs_compatibility_tools::value::object::is_instance;
use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_compatibility_tools::value::serialize::declare_class;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, PhpObject, Thrown, Value};

use crate::{ArrayCollection, Collection, ReadableCollection};

/// `Doctrine\Common\Collections\ArrayCollection`.
pub const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The name of the private property `$elements` in serialized data.
const ELEMENTS: &str = "\0Doctrine\\Common\\Collections\\ArrayCollection\0elements";

/// Lets each `unserialize()` that allows all classes make an
/// `ArrayCollection`, as PHP's autoloader does: for example for the user
/// that the Security component keeps in the session.
#[expect(
    clippy::disallowed_types,
    reason = "the type of a constructor in the class table"
)]
pub fn declare_unserialize() {
    let make = |properties: PhpArray| {
        let elements = match properties.get(&Key::from(ELEMENTS)) {
            Some(Value::Array(elements)) => elements.clone(),
            _ => PhpArray::new(),
        };
        Ok(ArrayCollectionObject::new(elements) as Object)
    };
    declare_class(ARRAY_COLLECTION, Arc::new(make));
}

const INTERFACES: [&str; 8] = [
    ARRAY_COLLECTION,
    "Doctrine\\Common\\Collections\\Collection",
    "Doctrine\\Common\\Collections\\ReadableCollection",
    "Doctrine\\Common\\Collections\\Selectable",
    "ArrayAccess",
    "Countable",
    "IteratorAggregate",
    "Traversable",
];

/// The names of the methods that a [`MethodCall`] can make.
pub const METHODS: [&str; 27] = [
    "add",
    "clear",
    "contains",
    "containsKey",
    "count",
    "current",
    "exists",
    "filter",
    "findFirst",
    "first",
    "forAll",
    "get",
    "getKeys",
    "getValues",
    "indexOf",
    "isEmpty",
    "key",
    "last",
    "map",
    "next",
    "partition",
    "reduce",
    "remove",
    "removeElement",
    "set",
    "slice",
    "toArray",
];

/// A `new ArrayCollection($elements)` object.
#[derive(Debug, Default)]
pub struct ArrayCollectionObject {
    inner: Mutex<ArrayCollection>,
}

impl ArrayCollectionObject {
    /// `new ArrayCollection($elements)`.
    #[expect(
        clippy::disallowed_types,
        reason = "a PHP object is shared by everything that holds it"
    )]
    pub fn new(elements: PhpArray) -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::new(ArrayCollection::new(elements)),
        })
    }

    /// `new ArrayCollection($elements)` as a property value.
    pub fn value(elements: PhpArray) -> Value {
        Value::Object(Self::new(elements))
    }

    /// The object behind a value, when it is one.
    #[expect(
        clippy::disallowed_types,
        reason = "a PHP object is shared by everything that holds it"
    )]
    pub fn from_value(value: &Value) -> Option<Arc<Self>> {
        downcast(value.as_object()?)
    }

    /// The collection, locked.
    #[expect(
        clippy::disallowed_methods,
        reason = "keeps the state of a lock poisoned by a panic elsewhere: PHP has no locks to poison"
    )]
    pub fn lock(&self) -> MutexGuard<'_, ArrayCollection> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// `$object instanceof T`, as the shared object.
#[expect(
    clippy::disallowed_types,
    reason = "a PHP object is shared by everything that holds it"
)]
pub fn downcast<T: PhpObject>(object: &Object) -> Option<Arc<T>> {
    let any: Arc<dyn Any + Send + Sync> = Object::clone(object);
    any.downcast::<T>().ok()
}

impl PhpObject for ArrayCollectionObject {
    fn class(&self) -> &str {
        ARRAY_COLLECTION
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    /// `serialize()` writes the private property `$elements`.
    fn magic_serialize(&self) -> Option<PhpArray> {
        let mut properties = PhpArray::new();
        properties.insert(ELEMENTS, Value::Array(self.lock().to_array()));
        Some(properties)
    }

    fn instance_of(&self, class: &str) -> bool {
        INTERFACES
            .iter()
            .any(|known| known.eq_ignore_ascii_case(class))
    }

    fn methods(&self) -> Vec<String> {
        METHODS.map(str::to_owned).into()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let call = MethodCall::new(ARRAY_COLLECTION, name, arguments)?;
        Some(call.and_then(|call| {
            if call.runs_closure() {
                // The closure can use this collection, so it is not locked.
                let mut elements = self.lock().clone();
                return call.apply(&mut elements);
            }
            call.apply(&mut *self.lock())
        }))
    }

    fn php_count(&self) -> Option<Result<i64, Thrown>> {
        Some(Ok(i64::try_from(self.lock().count()).unwrap_or(i64::MAX)))
    }

    fn traverse(&self) -> Option<Result<Vec<(Value, Value)>, Thrown>> {
        Some(Ok(pairs(&self.lock().to_array())))
    }

    /// `$collection[$offset]`: `offsetGet()` calls `get($offset)`.
    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        Some(key_argument(ARRAY_COLLECTION, "get", offset).map(|key| self.lock().offset_get(&key)))
    }

    /// `isset($collection[$offset])`: `offsetExists()` calls
    /// `containsKey($offset)`.
    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        Some(
            key_argument(ARRAY_COLLECTION, "containsKey", offset)
                .map(|key| self.lock().offset_exists(&key)),
        )
    }

    /// `$collection[$offset] = $value`: `offsetSet()` calls `add($value)`
    /// for a `null` offset (`$collection[] = $value` too), else
    /// `set($offset, $value)`.
    fn offset_set(&self, offset: Option<&Value>, value: Value) -> Option<Result<(), Thrown>> {
        Some(
            optional_key(ARRAY_COLLECTION, offset)
                .and_then(|key| self.lock().offset_set(key, value)),
        )
    }

    /// `unset($collection[$offset])`: `offsetUnset()` calls
    /// `remove($offset)`.
    fn offset_unset(&self, offset: &Value) -> Option<Result<(), Thrown>> {
        Some(
            key_argument(ARRAY_COLLECTION, "remove", offset)
                .map(|key| self.lock().offset_unset(&key)),
        )
    }
}

/// A collection's elements, as `foreach` gives them.
pub fn pairs(elements: &PhpArray) -> Vec<(Value, Value)> {
    elements
        .iter()
        .map(|(key, value)| (key.to_value(), value.clone()))
        .collect()
}

/// The `string|int $key` argument of a method of `class` (under
/// `strict_types`): PHP's `TypeError` for any other value, without its
/// `, called in <file> on line <n>` part.
pub fn key_argument(class: &str, method: &str, key: &Value) -> Result<Key, Thrown> {
    match key {
        Value::Int(index) => Ok(Key::Int(*index)),
        Value::String(name) => Ok(Key::from(name.clone())),
        _ => Err(Thrown::new(
            "TypeError",
            format!(
                "{class}::{method}(): Argument #1 ($key) must be of type string|int, {} given",
                match key {
                    Value::Bool(value) => value.to_string(),
                    _ => key.debug_type(),
                }
            ),
            0,
        )),
    }
}

/// The key of `offsetSet()`: `None` for `$collection[] = $value`.
pub fn optional_key(class: &str, offset: Option<&Value>) -> Result<Option<Key>, Thrown> {
    match offset {
        None | Some(Value::Null) => Ok(None),
        Some(offset) => key_argument(class, "set", offset).map(Some),
    }
}

/// The `Closure` argument of a method of `class`: PHP's `TypeError` for any
/// other value.
fn closure_argument(
    class: &str,
    method: &str,
    parameter: &str,
    argument: Value,
) -> Result<Value, Thrown> {
    if argument
        .as_object()
        .is_some_and(|object| is_instance(&**object, "Closure"))
    {
        return Ok(argument);
    }
    Err(Thrown::new(
        "TypeError",
        format!(
            "{class}::{method}(): Argument #1 (${parameter}) must be of type Closure, {} given",
            argument.value_name()
        ),
        0,
    ))
}

/// The elements of a collection for a method that calls a closure. PHP runs
/// the closure over a copy of the array, so the closure can use and change
/// the collection, which is not locked then.
fn copy(collection: &mut dyn Collection) -> Result<ArrayCollection, Thrown> {
    collection.to_array().map(ArrayCollection::new)
}

/// The object of a collection that a method made.
fn object(mut collection: Box<dyn Collection>) -> Result<Value, Thrown> {
    collection.to_array().map(ArrayCollectionObject::value)
}

/// `$closure(...$arguments)`.
fn run(closure: &Value, arguments: &[Value]) -> Result<Value, Thrown> {
    closure
        .as_object()
        .and_then(|object| object.call_method("__invoke", arguments))
        .unwrap_or_else(|| Err(Thrown::new("Error", "Value not callable", 0)))
}

/// Whether a closure gives a value that is true.
fn holds(closure: &Value, arguments: &[Value]) -> Result<bool, Thrown> {
    run(closure, arguments).map(|result| result.is_truthy())
}

/// `$collection->$name(...$arguments)`.
#[derive(Debug, Clone, PartialEq)]
pub enum MethodCall {
    /// `add($element)`.
    Add(Value),
    /// `clear()`.
    Clear,
    /// `contains($element)`.
    Contains(Value),
    /// `containsKey($key)`.
    ContainsKey(Key),
    /// `count()`.
    Count,
    /// `current()`.
    Current,
    /// `exists($p)`.
    Exists(Value),
    /// `filter($p)`.
    Filter(Value),
    /// `findFirst($p)`.
    FindFirst(Value),
    /// `first()`.
    First,
    /// `forAll($p)`.
    ForAll(Value),
    /// `get($key)`.
    Get(Key),
    /// `getKeys()`.
    GetKeys,
    /// `getValues()`.
    GetValues,
    /// `indexOf($element)`.
    IndexOf(Value),
    /// `isEmpty()`.
    IsEmpty,
    /// `key()`.
    Key,
    /// `last()`.
    Last,
    /// `map($func)`.
    Map(Value),
    /// `next()`.
    Next,
    /// `partition($p)`.
    Partition(Value),
    /// `reduce($func, $initial)`.
    Reduce(Value, Value),
    /// `remove($key)`.
    Remove(Key),
    /// `removeElement($element)`.
    RemoveElement(Value),
    /// `set($key, $value)`.
    Set(Key, Value),
    /// `slice($offset, $length)`.
    Slice(i64, Option<i64>),
    /// `toArray()`.
    ToArray,
}

impl MethodCall {
    /// The call of a method of `class`: `None` for a name that is not one
    /// of [`METHODS`].
    ///
    /// # Errors
    ///
    /// PHP's error for a missing argument or a key of another type.
    pub fn new(class: &str, name: &str, arguments: &[Value]) -> Option<Result<Self, Thrown>> {
        let name = METHODS
            .into_iter()
            .find(|method| method.eq_ignore_ascii_case(name))?;
        let required = match name {
            "set" => 2,
            "add" | "contains" | "containsKey" | "exists" | "filter" | "findFirst" | "forAll"
            | "get" | "indexOf" | "map" | "partition" | "reduce" | "remove" | "removeElement"
            | "slice" => 1,
            _ => 0,
        };
        if arguments.len() < required {
            return Some(Err(Thrown::new(
                "ArgumentCountError",
                format!(
                    "Too few arguments to function {class}::{name}(), {} passed and {} {required} expected",
                    arguments.len(),
                    if matches!(name, "reduce" | "slice") {
                        "at least"
                    } else {
                        "exactly"
                    },
                ),
                0,
            )));
        }
        let argument = |index: usize| arguments.get(index).cloned().unwrap_or(Value::Null);
        // The caller has no `strict_types`: a boolean or a float becomes an
        // integer.
        let key = || match argument(0) {
            key @ (Value::Bool(_) | Value::Float(_)) => Ok(Key::Int(to_int(&key))),
            key => key_argument(class, name, &key),
        };
        let closure = |parameter| closure_argument(class, name, parameter, argument(0));
        Some(Ok(match name {
            "add" => Self::Add(argument(0)),
            "clear" => Self::Clear,
            "contains" => Self::Contains(argument(0)),
            "containsKey" => return Some(key().map(Self::ContainsKey)),
            "count" => Self::Count,
            "current" => Self::Current,
            "exists" => return Some(closure("p").map(Self::Exists)),
            "filter" => return Some(closure("p").map(Self::Filter)),
            "findFirst" => return Some(closure("p").map(Self::FindFirst)),
            "first" => Self::First,
            "forAll" => return Some(closure("p").map(Self::ForAll)),
            "get" => return Some(key().map(Self::Get)),
            "getKeys" => Self::GetKeys,
            "getValues" => Self::GetValues,
            "indexOf" => Self::IndexOf(argument(0)),
            "isEmpty" => Self::IsEmpty,
            "key" => Self::Key,
            "last" => Self::Last,
            "map" => return Some(closure("func").map(Self::Map)),
            "next" => Self::Next,
            "partition" => return Some(closure("p").map(Self::Partition)),
            "reduce" => {
                return Some(closure("func").map(|func| Self::Reduce(func, argument(1))));
            }
            "remove" => return Some(key().map(Self::Remove)),
            "removeElement" => Self::RemoveElement(argument(0)),
            "set" => return Some(key().map(|key| Self::Set(key, argument(1)))),
            "slice" => {
                let length = argument(1);
                Self::Slice(
                    to_int(&argument(0)),
                    (!length.is_null()).then(|| to_int(&length)),
                )
            }
            _ => Self::ToArray,
        }))
    }

    /// Whether the method calls a closure of the caller.
    const fn runs_closure(&self) -> bool {
        matches!(
            self,
            Self::Exists(_)
                | Self::Filter(_)
                | Self::FindFirst(_)
                | Self::ForAll(_)
                | Self::Map(_)
                | Self::Partition(_)
                | Self::Reduce(..)
        )
    }

    /// Makes the call on a collection.
    ///
    /// # Errors
    ///
    /// What the method throws.
    pub fn apply(self, collection: &mut dyn Collection) -> Result<Value, Thrown> {
        let key_value = |key: Option<Key>| key.map(|key| key.to_value());
        Ok(match self {
            Self::Add(element) => {
                collection.add(element)?;
                Value::Null
            }
            Self::Clear => {
                collection.clear()?;
                Value::Null
            }
            Self::Contains(element) => Value::Bool(collection.contains(&element)?),
            Self::ContainsKey(key) => Value::Bool(collection.contains_key(&key)?),
            Self::Count => Value::Int(i64::try_from(collection.count()?).unwrap_or(i64::MAX)),
            Self::Current => collection.current()?,
            Self::Exists(p) => {
                Value::Bool(copy(collection)?.try_exists(&mut |key, element| {
                    holds(&p, &[key.to_value(), element.clone()])
                })?)
            }
            Self::Filter(p) => {
                object(copy(collection)?.try_filter(&mut |element, key| {
                    holds(&p, &[element.clone(), key.to_value()])
                })?)?
            }
            Self::FindFirst(p) => copy(collection)?.try_find_first(&mut |key, element| {
                holds(&p, &[key.to_value(), element.clone()])
            })?,
            Self::First => collection.first()?,
            Self::ForAll(p) => {
                Value::Bool(copy(collection)?.try_for_all(&mut |key, element| {
                    holds(&p, &[key.to_value(), element.clone()])
                })?)
            }
            Self::Get(key) => collection.get(&key)?,
            Self::GetKeys => Value::Array(collection.get_keys()?),
            Self::GetValues => Value::Array(collection.get_values()?),
            // `array_search()` gives `false` when there is no such element.
            Self::IndexOf(element) => {
                key_value(collection.index_of(&element)?).unwrap_or(Value::Bool(false))
            }
            Self::IsEmpty => Value::Bool(collection.is_empty()?),
            Self::Key => key_value(collection.key()?).unwrap_or(Value::Null),
            Self::Last => collection.last()?,
            Self::Map(func) => object(
                copy(collection)?.try_map(&mut |element| run(&func, slice::from_ref(element)))?,
            )?,
            Self::Next => collection.next()?,
            Self::Partition(p) => {
                let (matches, others) = copy(collection)?.try_partition(&mut |key, element| {
                    holds(&p, &[key.to_value(), element.clone()])
                })?;
                PhpArray::list([object(matches)?, object(others)?]).into()
            }
            Self::Reduce(func, initial) => copy(collection)?.try_reduce(
                &mut |carry, element| run(&func, &[carry, element.clone()]),
                initial,
            )?,
            Self::Remove(key) => collection.remove(&key)?,
            Self::RemoveElement(element) => Value::Bool(collection.remove_element(&element)?),
            Self::Set(key, value) => {
                collection.set(key, value)?;
                Value::Null
            }
            Self::Slice(offset, length) => Value::Array(collection.slice(offset, length)?),
            Self::ToArray => Value::Array(collection.to_array()?),
        })
    }
}
