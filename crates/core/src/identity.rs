//! Application identity and trusted authentication evidence.

use std::error;

/// An application entity whose access rights can be evaluated.
///
/// The identifier may be unsized, so a principal can expose a `str` it owns as
/// `type Id = str`. Code that needs an owned identifier, a hash or a printable form
/// states that bound where it needs it, such as `P::Id: ToOwned` or `P::Id: Hash`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a `Principal`",
    label = "not a principal, nor a view of the principal this request expects",
    note = "implement `Principal` for `{Self}`, or implement `Borrow<P>` for it to pass it as a view of the principal `P`"
)]
pub trait Principal: Send + Sync {
    /// The application's principal identifier.
    type Id: Eq + Send + Sync + ?Sized;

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
    type Error: error::Error + Send + Sync + 'static;

    /// Returns `None` when the identity has no corresponding application principal.
    fn resolve(
        &self,
        identity: &I,
    ) -> impl Future<Output = Result<Option<Self::Principal>, Self::Error>> + Send;
}
