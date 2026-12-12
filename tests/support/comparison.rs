//! Preserve the observed and expected property values on mismatch.

use std::fmt::{self, Debug, Display, Formatter};

/// A property comparison that disagreed with its expected values.
#[derive(Debug)]
pub(super) struct PropertyMismatch<T> {
    context: &'static str,
    observed: T,
    expected: T,
}

impl<T: Debug> Display for PropertyMismatch<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: observed {:?}, expected {:?}",
            self.context, self.observed, self.expected
        )
    }
}

/// Compare the property's native values and keep both on a mismatch.
pub(super) fn compare<T: PartialEq>(
    observed: T,
    expected: T,
    context: &'static str,
) -> Result<(), PropertyMismatch<T>> {
    if observed == expected {
        Ok(())
    } else {
        Err(PropertyMismatch {
            context,
            observed,
            expected,
        })
    }
}
