//! Typed application and security data loading.

use std::error;

/// Loads one kind of data identified by an application-owned key type.
///
/// A backend can implement this trait for several key types. This capability is
/// distinct from framework dependency injection and from stateful stores.
pub trait DataResolver<K: Sync + ?Sized>: Send + Sync {
    /// The data returned for a matching key.
    type Value: Send;
    /// A backend failure, distinct from a missing value.
    type Error: error::Error + Send + Sync + 'static;

    /// Returns `None` when no value exists for this key.
    fn resolve(
        &self,
        key: &K,
    ) -> impl Future<Output = Result<Option<Self::Value>, Self::Error>> + Send;
}
