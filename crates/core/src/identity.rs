//! Application identity and trusted authentication evidence.

use std::future::Future;

/// An application entity whose access rights can be evaluated.
pub trait Principal: Send + Sync {
    /// The application's principal identifier.
    type Id: Clone + Eq + Send + Sync;

    /// Returns this principal's identifier.
    fn id(&self) -> &Self::Id;
}

/// Application-owned evidence established by a trusted authentication boundary.
///
/// Implementors are responsible for validating the evidence before exposing it.
/// This trait does not verify claims or enforce how evidence is constructed.
pub trait AuthenticationEvidence: Send + Sync {
    /// The application entity established by authentication.
    type Principal: Principal;

    /// Returns the authenticated principal.
    fn principal(&self) -> &Self::Principal;
}

/// Maps an authenticated external identity to an application principal.
pub trait IdentityResolver<I: Sync + ?Sized>: Send + Sync {
    /// The application entity associated with an identity.
    type Principal: Principal;
    /// A failure to resolve the identity, distinct from an absent mapping.
    type Error: Send;

    /// Returns `None` when the identity has no corresponding application principal.
    fn resolve(
        &self,
        identity: &I,
    ) -> impl Future<Output = Result<Option<Self::Principal>, Self::Error>> + Send;
}
