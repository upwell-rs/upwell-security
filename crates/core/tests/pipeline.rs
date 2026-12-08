//! Composes authentication, identity resolution and authorization end to end.
//!
//! The pipeline is generic over every contract, so it checks that the signatures fit
//! together the way an adapter would use them, and that backend errors can be boxed
//! with `?` as an adapter's error source.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use upwell_security_core::{
    AuthResult, Authenticator, AuthorizationRequest, Authorizer, Decision, IdentityResolver,
    Principal, Resource,
};

/// Failures of the key store backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyStoreError {
    Unavailable,
}

impl fmt::Display for KeyStoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("key store unavailable")
    }
}

impl Error for KeyStoreError {}

/// Verifies API keys against a fixed table, or fails as an unreachable backend.
struct KeyStore {
    keys: HashMap<&'static str, u64>,
    available: bool,
}

impl Authenticator<str> for KeyStore {
    type Identity = u64;
    type Error = KeyStoreError;

    async fn authenticate(&self, key: &str) -> Result<AuthResult<u64>, KeyStoreError> {
        if !self.available {
            return Err(KeyStoreError::Unavailable);
        }

        let result = match self.keys.get(key) {
            Some(&account) => AuthResult::Authenticated(account),
            None => AuthResult::Rejected,
        };

        Ok(result)
    }
}

/// A user whose name is its identifier, exposed as an unsized `str`.
struct User {
    name: String,
}

impl Principal for User {
    type Id = str;

    fn id(&self) -> &str {
        &self.name
    }
}

/// Maps account numbers to users.
struct Directory {
    users: HashMap<u64, &'static str>,
}

impl IdentityResolver<u64> for Directory {
    type Principal = User;
    type Error = KeyStoreError;

    async fn resolve(&self, account: &u64) -> Result<Option<User>, KeyStoreError> {
        let user = self.users.get(account).map(|&name| User {
            name: name.to_owned(),
        });

        Ok(user)
    }
}

/// A document owned by one user.
struct Document {
    owner: &'static str,
}

/// The operations supported by a document.
#[derive(Debug, Clone, Copy)]
enum DocumentAction {
    Read,
    Delete,
}

impl Resource for Document {
    type Action = DocumentAction;
}

/// Lets every user read, and only the owner delete.
struct OwnerMayDelete;

impl Authorizer<User, Document> for OwnerMayDelete {
    type Error = KeyStoreError;

    async fn check(
        &self,
        request: AuthorizationRequest<'_, User, Document>,
    ) -> Result<Decision, KeyStoreError> {
        let decision = match request.action {
            DocumentAction::Read => Decision::Allow,
            DocumentAction::Delete if request.principal.id() == request.resource.owner => {
                Decision::Allow
            }
            DocumentAction::Delete => Decision::Deny,
        };

        Ok(decision)
    }
}

/// Authenticates a key, resolves its principal and checks access, failing closed.
async fn access<A, I, Z, R>(
    authenticator: &A,
    resolver: &I,
    authorizer: &Z,
    key: &str,
    action: &R::Action,
    resource: &R,
) -> Result<Decision, Box<dyn Error + Send + Sync>>
where
    A: Authenticator<str>,
    A::Identity: Sync,
    I: IdentityResolver<A::Identity>,
    Z: Authorizer<I::Principal, R>,
    R: Resource,
{
    let AuthResult::Authenticated(identity) = authenticator.authenticate(key).await? else {
        return Ok(Decision::Deny);
    };

    let Some(principal) = resolver.resolve(&identity).await? else {
        return Ok(Decision::Deny);
    };

    let request = AuthorizationRequest::builder()
        .principal(&principal)
        .action(action)
        .resource(resource)
        .build();

    Ok(authorizer.check(request).await?)
}

/// Polls a future that never waits, so the test needs no async runtime.
fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());

    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("test backends complete without waiting"),
    }
}

fn key_store(available: bool) -> KeyStore {
    KeyStore {
        keys: HashMap::from([("ada-key", 1), ("orphan-key", 99)]),
        available,
    }
}

#[test]
fn pipeline_allows_only_what_every_stage_accepts() {
    let cases = [
        ("ada-key", DocumentAction::Read, "grace", Decision::Allow),
        ("ada-key", DocumentAction::Delete, "grace", Decision::Deny),
        ("ada-key", DocumentAction::Delete, "ada", Decision::Allow),
        ("wrong-key", DocumentAction::Read, "ada", Decision::Deny),
        ("orphan-key", DocumentAction::Read, "ada", Decision::Deny),
    ];

    let keys = key_store(true);
    let directory = Directory {
        users: HashMap::from([(1, "ada")]),
    };

    for (key, action, owner, expected) in cases {
        let document = Document { owner };
        let decision = ready(access(
            &keys,
            &directory,
            &OwnerMayDelete,
            key,
            &action,
            &document,
        ))
        .expect("an available backend returns a decision");

        assert_eq!(
            decision, expected,
            "{key} {action:?} on a document owned by {owner}"
        );
    }
}

#[test]
fn backend_failure_is_an_error_not_a_denial() {
    let keys = key_store(false);
    let directory = Directory {
        users: HashMap::from([(1, "ada")]),
    };
    let document = Document { owner: "ada" };

    let error = ready(access(
        &keys,
        &directory,
        &OwnerMayDelete,
        "ada-key",
        &DocumentAction::Read,
        &document,
    ))
    .expect_err("an unavailable backend must not produce a decision");

    assert_eq!(
        error.downcast_ref::<KeyStoreError>(),
        Some(&KeyStoreError::Unavailable),
    );
}
