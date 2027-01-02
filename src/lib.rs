//! An unofficial Rust port of
//! [doctrine/collections](https://github.com/doctrine/collections) 3.1.1:
//! collections of PHP values with filters, and criteria that select and sort
//! their elements.
//!
//! The elements are PHP values ([`Value`]) with PHP array keys, in the order of
//! PHP. A PHP closure is a Rust closure over those values, and a PHP exception is
//! a [`Thrown`].
//!
//! [`Value`]: php2rs_compatibility_tools::value::Value
//! [`Thrown`]: php2rs_compatibility_tools::value::Thrown
//!
//! ```
//! use php2rs_doctrine_collections::{ArrayCollection, Criteria, Order};
//! use php2rs_compatibility_tools::value::{Value, php_array};
//!
//! let collection = ArrayCollection::new(php_array![
//!     "a" => php_array!["name" => "b", "rank" => 2],
//!     "b" => php_array!["name" => "a", "rank" => 1],
//!     "c" => php_array!["name" => "c", "rank" => 3],
//! ]);
//!
//! let mut criteria = Criteria::create();
//! criteria.r#where(Criteria::expr().gt("rank", 1));
//! criteria.order_by([("name", Order::Ascending)]);
//!
//! let matched = collection.matching(&criteria).unwrap();
//! assert_eq!(matched.get_keys(), php_array!["a", "c"]);
//! assert_eq!(matched.count(), 2);
//! assert!(matched.contains_key(&"c".into()));
//! assert_eq!(
//!     collection.get(&"b".into()),
//!     Value::Array(php_array!["name" => "a", "rank" => 1])
//! );
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/doctrine--collections-rs/blob/main/docs/differences.md
//!
//! Upstream: none

#![forbid(unsafe_code)]

mod abstract_lazy_collection;
mod array_collection;
mod collection;
mod criteria;
pub mod deprecations;
pub mod expr;
mod expression_builder;
pub mod object;
mod order;
mod php;
mod readable_collection;
pub mod reflection;
mod selectable;
mod sort_direction;

pub use abstract_lazy_collection::{AbstractLazyCollection, DoInitialize};
pub use array_collection::{ArrayCollection, ArrayCollectionClass};
pub use collection::Collection;
pub use criteria::{Criteria, Direction};
pub use expression_builder::ExpressionBuilder;
pub use order::Order;
pub use readable_collection::{Partition, ReadableCollection};
pub use selectable::Selectable;
pub use sort_direction::SortDirection;
