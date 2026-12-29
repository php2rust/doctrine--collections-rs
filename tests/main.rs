//! The integration tests, built as one binary: one link instead of one per
//! file. Each `tests/*.rs` file is a module; the shared helpers are
//! compiled once here.
//!
//! Upstream: none

#![allow(
    clippy::disallowed_names,
    clippy::doc_markdown,
    clippy::expect_used,
    clippy::unwrap_used,
    non_snake_case,
    reason = "test code; a panic is a test failure"
)]

mod common;

mod abstract_lazy_array_collection_test;
mod abstract_lazy_collection_test;
mod array_collection_test;
mod closure_errors_test;
mod closure_expression_visitor_test;
mod collection_test;
mod collections_vectors;
mod criteria_test;
mod derived_collection_test;
mod expr_comparison_test;
mod expr_composite_expression_test;
mod expr_value_test;
mod expression_builder_test;
mod object_test;
