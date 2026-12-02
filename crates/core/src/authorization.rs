//! Typed access requests, authorization decisions, and optional policy evaluation.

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
/// The action must belong to the resource's vocabulary: a request pairing a
/// resource with another resource's action does not compile. The request only
/// holds references, so it is `Copy` and can be handed to several policies.
#[derive(Debug)]
#[non_exhaustive]
pub struct AuthorizationRequest<'a, P, R, C>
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

impl<'a, P, R, C> AuthorizationRequest<'a, P, R, C>
where
    P: Principal + ?Sized,
    R: Resource + ?Sized,
    C: Sync + ?Sized,
{
    /// Borrows the inputs needed for an access decision.
    #[must_use]
    pub fn new(principal: &'a P, action: &'a R::Action, resource: &'a R, context: &'a C) -> Self {
        Self {
            principal,
            action,
            resource,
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
pub trait Authorizer<P, R, C>: Send + Sync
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
pub trait Policy<P, R, C>: Send + Sync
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
