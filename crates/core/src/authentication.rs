//! Credential verification and interaction contracts, without concrete mechanisms.

use std::error;

/// The outcome of verifying credentials; backend failures are returned separately.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[must_use]
pub enum AuthResult<I> {
    /// The credentials established this identity.
    Authenticated(I),
    /// The supplied credentials were not accepted.
    Rejected,
}

/// Verifies one application-defined credential type.
pub trait Authenticator<C: Sync + ?Sized>: Send + Sync {
    /// The identity established by accepted credentials.
    type Identity: Send;
    /// An operational failure, distinct from rejected credentials.
    type Error: error::Error + Send + Sync + 'static;

    /// Verifies credentials without prescribing a transport or session lifecycle.
    fn authenticate(
        &self,
        credentials: &C,
    ) -> impl Future<Output = Result<AuthResult<Self::Identity>, Self::Error>> + Send;
}

/// One step's outcome in an application-defined authentication interaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[must_use]
pub enum FlowResult<S, C, O> {
    /// The interaction needs another input.
    Continue {
        /// State required by the next step; treat it according to the mechanism's trust rules.
        state: S,
        /// A transport-independent challenge defined by the mechanism.
        challenge: C,
    },
    /// The interaction completed successfully.
    Complete(O),
    /// The interaction was rejected.
    Rejected,
}

/// Describes a multi-step interaction without implementing an authentication flow.
///
/// State validation, expiry, replay prevention, persistence, and cancellation belong
/// to the mechanism. Passing `None` starts an interaction; `Some` resumes one.
pub trait AuthenticationFlow: Send + Sync {
    /// Input supplied for this step.
    type Input: Send;
    /// Mechanism-specific continuation state.
    type State: Send;
    /// Mechanism-specific challenge for the caller.
    type Challenge: Send;
    /// The successful interaction's output.
    type Output: Send;
    /// An operational or protocol failure, distinct from rejection.
    type Error: error::Error + Send + Sync + 'static;

    /// Advances an interaction by one step.
    #[expect(
        clippy::type_complexity,
        reason = "State, challenge, output, and error are independent parts of the flow contract."
    )]
    fn advance(
        &self,
        state: Option<Self::State>,
        input: Self::Input,
    ) -> impl Future<
        Output = Result<FlowResult<Self::State, Self::Challenge, Self::Output>, Self::Error>,
    > + Send;
}
