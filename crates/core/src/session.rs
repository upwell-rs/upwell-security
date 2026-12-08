//! Optional session persistence, independent of authentication mechanisms.

use std::error;

/// Persists application-defined sessions without prescribing their lifecycle.
///
/// Implementors define expiry and write semantics. These operations do not imply
/// atomic rotation or one-time consumption; mechanisms needing those guarantees
/// require an additional, explicit contract.
pub trait SessionStore: Send + Sync {
    /// The application's session identifier, which may be borrowed as a string.
    type Id: Sync + ?Sized;
    /// The application's session record.
    type Session: Send + Sync;
    /// A persistence failure.
    type Error: error::Error + Send + Sync + 'static;

    /// Loads a session, returning `None` when no usable record exists.
    fn load(
        &self,
        id: &Self::Id,
    ) -> impl Future<Output = Result<Option<Self::Session>, Self::Error>> + Send;

    /// Persists the session under the supplied identifier.
    fn save(
        &self,
        id: &Self::Id,
        session: &Self::Session,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send;

    /// Deletes the identified session, succeeding if it is already absent.
    fn delete(&self, id: &Self::Id) -> impl Future<Output = Result<(), Self::Error>> + Send;
}
