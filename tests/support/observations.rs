//! Preserve complete observations when a Unicode property contract fails.

use std::fmt::{self, Debug, Display, Formatter};

/// Property observations that failed their contract.
#[derive(Debug)]
pub(super) struct UnexpectedProperties<T> {
    context: &'static str,
    observed: T,
}

impl<T: Debug> Display for UnexpectedProperties<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}: observed {:?}", self.context, self.observed)
    }
}

/// Evaluate a property contract and keep its complete observations on failure.
pub(super) fn require<T>(
    observed: T,
    context: &'static str,
    valid: impl FnOnce(&T) -> bool,
) -> Result<(), UnexpectedProperties<T>> {
    if valid(&observed) {
        Ok(())
    } else {
        Err(UnexpectedProperties { context, observed })
    }
}
