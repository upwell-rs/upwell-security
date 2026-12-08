//! Typed access requests, authorization decisions, and optional policy evaluation.

use std::borrow::Borrow;
use std::error;

use crate::Principal;

/// A resource and the vocabulary of actions supported by it.
pub trait Resource: Send + Sync {
    /// An operation that can be requested on this resource type.
    type Action: Send + Sync;
}

/// The final access decision; errors never imply permission to proceed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[must_use]
pub enum Decision {
    /// Access is permitted.
    Allow,
    /// Access is denied.
    Deny,
}

/// An individual policy's effect before an authorizer combines applicable rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[must_use]
pub enum PolicyEffect {
    /// This policy permits access.
    Permit,
    /// This policy forbids access.
    Forbid,
    /// This policy does not apply to the request.
    NotApplicable,
}

/// A borrowed principal-action-resource-context access request.
///
/// Requests are built with named setters, so each role is visible where the
/// request is made. The context is optional and defaults to `()`:
///
/// ```
/// use upwell_security_core::{AuthorizationRequest, Principal, Resource};
///
/// struct User(u64);
///
/// impl Principal for User {
///     type Id = u64;
///
///     fn id(&self) -> &u64 {
///         &self.0
///     }
/// }
///
/// struct Document;
///
/// enum DocumentAction {
///     Read,
/// }
///
/// impl Resource for Document {
///     type Action = DocumentAction;
/// }
///
/// let request = AuthorizationRequest::builder()
///     .principal(&User(7))
///     .action(&DocumentAction::Read)
///     .resource(&Document)
///     .build();
/// let in_tenant = request.with_context("example-org");
///
/// assert_eq!(request.context, &());
/// assert_eq!(in_tenant.context, "example-org");
/// ```
///
/// The principal setter accepts any view that implements [`Borrow`] for the
/// principal type, so an application with several views of an account
/// implements `Borrow<User>` once and passes whichever view it holds. `&User`,
/// `Arc<User>` and `Box<User>` already qualify:
///
/// ```
/// # use std::borrow::Borrow;
/// # use std::sync::Arc;
/// # use upwell_security_core::{AuthorizationRequest, Principal, Resource};
/// # struct User(u64);
/// # impl Principal for User {
/// #     type Id = u64;
/// #     fn id(&self) -> &u64 {
/// #         &self.0
/// #     }
/// # }
/// # struct Document;
/// # enum DocumentAction {
/// #     Read,
/// # }
/// # impl Resource for Document {
/// #     type Action = DocumentAction;
/// # }
/// /// The stored account, of which `User` is the security view.
/// struct Account {
///     user: User,
///     email: String,
/// }
///
/// impl Borrow<User> for Account {
///     fn borrow(&self) -> &User {
///         &self.user
///     }
/// }
///
/// let account = Account {
///     user: User(7),
///     email: "ada@example.org".to_owned(),
/// };
/// let shared = Arc::new(User(8));
///
/// let request: AuthorizationRequest<'_, User, Document> = AuthorizationRequest::builder()
///     .principal(&account)
///     .action(&DocumentAction::Read)
///     .resource(&Document)
///     .build();
/// let from_arc: AuthorizationRequest<'_, User, Document> = AuthorizationRequest::builder()
///     .principal(&shared)
///     .action(&DocumentAction::Read)
///     .resource(&Document)
///     .build();
///
/// assert_eq!(request.principal.id(), &7);
/// assert_eq!(from_arc.principal.id(), &8);
/// ```
///
/// When the request goes straight to an [`Authorizer`], the authorizer fixes the
/// principal type and no annotation is needed. Views must be cheap borrows that
/// keep `Borrow`'s contract: if both types implement `Eq`, `Ord` or `Hash`, they
/// must agree. A view that has to be computed belongs where principals are
/// produced, in the application's [`IdentityResolver`](crate::IdentityResolver).
///
/// The action must belong to the resource's vocabulary: a request pairing a
/// resource with another resource's action does not compile. The request only
/// holds references, so it is `Copy` and can be handed to several policies.
#[derive(Debug)]
#[non_exhaustive]
pub struct AuthorizationRequest<'a, P, R, C = ()>
where
    P: Principal + ?Sized,
    R: Resource + ?Sized,
    C: Sync + ?Sized,
{
    /// The principal whose access rights are being evaluated.
    pub principal: &'a P,
    /// The requested operation, tied to the resource type.
    pub action: &'a R::Action,
    /// The resource being accessed.
    pub resource: &'a R,
    /// Application-defined circumstances relevant to the decision.
    pub context: &'a C,
}

#[bon::bon]
impl<'a, P, R> AuthorizationRequest<'a, P, R>
where
    P: Principal + ?Sized,
    R: Resource + ?Sized,
{
    /// Starts a request without context; add one with [`with_context`](Self::with_context).
    #[builder]
    pub fn new<V>(
        /// The principal whose access rights are being evaluated, or any view of it.
        principal: &'a V,
        /// The requested operation, which must be one of the resource's actions.
        action: &'a R::Action,
        /// The resource being accessed.
        resource: &'a R,
    ) -> Self
    where
        V: Borrow<P> + ?Sized,
    {
        Self {
            principal: principal.borrow(),
            action,
            resource,
            context: &(),
        }
    }
}

impl<'a, P, R, C> AuthorizationRequest<'a, P, R, C>
where
    P: Principal + ?Sized,
    R: Resource + ?Sized,
    C: Sync + ?Sized,
{
    /// Returns the same request carrying `context` in place of the current one.
    #[must_use]
    pub fn with_context<D>(self, context: &'a D) -> AuthorizationRequest<'a, P, R, D>
    where
        D: Sync + ?Sized,
    {
        AuthorizationRequest {
            principal: self.principal,
            action: self.action,
            resource: self.resource,
            context,
        }
    }
}

impl<P, R, C> Clone for AuthorizationRequest<'_, P, R, C>
where
    P: Principal + ?Sized,
    R: Resource + ?Sized,
    C: Sync + ?Sized,
{
    fn clone(&self) -> Self {
        *self
    }
}

impl<P, R, C> Copy for AuthorizationRequest<'_, P, R, C>
where
    P: Principal + ?Sized,
    R: Resource + ?Sized,
    C: Sync + ?Sized,
{
}

/// Evaluates access independently of the underlying authorization strategy.
///
/// The request carries an already-resolved principal. Authorizers may load
/// permission data (roles, grants, relationships), for example through a
/// [`DataResolver`](crate::DataResolver), but never resolve the principal:
/// identity resolution happens before a request exists, in an
/// [`IdentityResolver`](crate::IdentityResolver).
///
/// The context defaults to `()`, so `impl Authorizer<User, Document>` covers
/// requests built without one.
pub trait Authorizer<P, R, C = ()>: Send + Sync
where
    P: Principal + ?Sized,
    R: Resource + ?Sized,
    C: Sync + ?Sized,
{
    /// An evaluation failure, distinct from an explicit denial.
    type Error: error::Error + Send + Sync + 'static;

    /// Returns an access decision, preserving operational failures as errors.
    fn check(
        &self,
        request: AuthorizationRequest<'_, P, R, C>,
    ) -> impl Future<Output = Result<Decision, Self::Error>> + Send;
}

/// An optional authorization rule; authorizers need not use policies.
///
/// Like [`Authorizer`], the context defaults to `()`.
pub trait Policy<P, R, C = ()>: Send + Sync
where
    P: Principal + ?Sized,
    R: Resource + ?Sized,
    C: Sync + ?Sized,
{
    /// A policy evaluation failure.
    type Error: error::Error + Send + Sync + 'static;

    /// Evaluates this rule without imposing policy-combination semantics.
    fn evaluate(
        &self,
        request: AuthorizationRequest<'_, P, R, C>,
    ) -> impl Future<Output = Result<PolicyEffect, Self::Error>> + Send;
}
