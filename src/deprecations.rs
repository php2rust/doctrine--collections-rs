//! What the port reports to doctrine/deprecations
//! ([`Deprecation`]), as the package `doctrine/collections`.
//!
//! A deprecation is triggered from functions that give no `Thrown` of an
//! error handler: what a handler throws for a deprecation is dropped here,
//! where PHP lets it leave the function. The place the deprecated function
//! was called from is not known (`native code:0` in the message).
//!
//! Upstream: none

use std::fmt::{self, Display};

pub use php2rust_doctrine_deprecations::Deprecation;

/// The message, built only when a backend uses it.
struct Message<F>(F);

impl<F: Fn() -> String> Display for Message<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&(self.0)())
    }
}

/// `Deprecation::enableTrackingDeprecations()`.
pub fn enable_tracking_deprecations() {
    Deprecation::enable_tracking_deprecations();
}

/// `Deprecation::disable()`.
pub fn disable() {
    Deprecation::disable();
}

/// How many times the deprecation `link` was triggered on this thread
/// while it was not disabled.
pub fn count(link: &str) -> i64 {
    Deprecation::count(link)
}

/// `Deprecation::trigger('doctrine/collections', $link, $message, ...)`.
#[track_caller]
pub(crate) fn trigger(link: &str, message: impl Fn() -> String) {
    let _ = Deprecation::trigger("doctrine/collections", link, Message(message));
}

/// The link of the `accessRawFieldValues` deprecation.
pub(crate) const ACCESS_RAW_FIELD_VALUES: &str = "https://github.com/doctrine/collections/pull/486";

/// `Deprecation::trigger()` for an `accessRawFieldValues` argument passed
/// to `method` (`__METHOD__`).
#[track_caller]
pub(crate) fn trigger_access_raw_field_values(method: &str) {
    trigger(ACCESS_RAW_FIELD_VALUES, || {
        format!(
            "The `accessRawFieldValues` parameter passed to {method} is deprecated and a no-op. You can remove it."
        )
    });
}
