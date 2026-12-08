//! Checks downstream implementations, borrowing, and the public future guarantees.

use std::borrow::Borrow;
use std::convert::Infallible;
use std::sync::Arc;

use upwell_security_core::{
    AuthResult, AuthenticationEvidence, AuthenticationFlow, Authenticator, AuthorizationRequest,
    Authorizer, DataResolver, Decision, IdentityResolver, Policy, PolicyEffect, Principal,
    Resource, SessionStore,
};

/// An application-owned principal without a required user schema.
struct Account(u64);

impl Principal for Account {
    type Id = u64;

    fn id(&self) -> &Self::Id {
        &self.0
    }
}

/// Application-owned evidence, constructed by the application's trusted boundary.
struct Evidence(Account);

impl AuthenticationEvidence for Evidence {
    type Principal = Account;

    fn principal(&self) -> &Self::Principal {
        &self.0
    }
}

/// A resource with its own action vocabulary.
struct Document;

/// The operations supported by a document.
enum DocumentAction {
    Read,
}

impl Resource for Document {
    type Action = DocumentAction;
}

/// A consumer fixture checking that borrowed strings need no owned wrappers.
struct Backend;

impl Authenticator<str> for Backend {
    type Identity = u64;
    type Error = Infallible;

    async fn authenticate(&self, _credentials: &str) -> Result<AuthResult<u64>, Infallible> {
        Ok(AuthResult::Rejected)
    }
}

impl IdentityResolver<u64> for Backend {
    type Principal = Account;
    type Error = Infallible;

    async fn resolve(&self, identity: &u64) -> Result<Option<Account>, Infallible> {
        Ok(Some(Account(*identity)))
    }
}

impl DataResolver<str> for Backend {
    type Value = u64;
    type Error = Infallible;

    async fn resolve(&self, _key: &str) -> Result<Option<u64>, Infallible> {
        Ok(None)
    }
}

impl Authorizer<Account, Document> for Backend {
    type Error = Infallible;

    async fn check(
        &self,
        _request: AuthorizationRequest<'_, Account, Document>,
    ) -> Result<Decision, Infallible> {
        Ok(Decision::Deny)
    }
}

impl Policy<Account, Document> for Backend {
    type Error = Infallible;

    async fn evaluate(
        &self,
        _request: AuthorizationRequest<'_, Account, Document>,
    ) -> Result<PolicyEffect, Infallible> {
        Ok(PolicyEffect::NotApplicable)
    }
}

impl SessionStore for Backend {
    type Id = str;
    type Session = u64;
    type Error = Infallible;

    async fn load(&self, _id: &str) -> Result<Option<u64>, Infallible> {
        Ok(None)
    }

    async fn save(&self, _id: &str, _session: &u64) -> Result<(), Infallible> {
        Ok(())
    }

    async fn delete(&self, _id: &str) -> Result<(), Infallible> {
        Ok(())
    }
}

fn assert_send<T: Send>(_: T) {}

fn assert_spawnable<T: Future + Send + 'static>(_: T) {}

fn authentication_future<A: Authenticator<str>>(
    authenticator: &A,
) -> impl Future<Output = Result<AuthResult<A::Identity>, A::Error>> + Send {
    authenticator.authenticate("credentials")
}

/// The shape a caller hands to a runtime's spawn: owned inputs and a shared backend.
async fn spawnable_authentication<A: Authenticator<str>>(
    authenticator: Arc<A>,
    credentials: String,
) {
    let _ = authenticator.authenticate(&credentials).await;
}

/// Proves, for every authenticator rather than one fixture, that the future is spawnable.
fn assert_any_authenticator_is_spawnable<A>(authenticator: Arc<A>)
where
    A: Authenticator<str> + 'static,
    A::Identity: 'static,
{
    assert_spawnable(spawnable_authentication(
        authenticator,
        "credentials".to_owned(),
    ));
}

fn flow_future<F: AuthenticationFlow>(flow: &F, input: F::Input) -> impl Future + Send {
    flow.advance(None, input)
}

#[test]
fn downstream_async_implementations_produce_send_futures() {
    let identity = 7;
    let session = 9;
    let principal = Account(identity);
    let document = Document;
    let action = DocumentAction::Read;

    let backend = Backend;
    let request = AuthorizationRequest::builder()
        .principal(&principal)
        .action(&action)
        .resource(&document)
        .build();

    assert_send(authentication_future(&backend));
    assert_send(IdentityResolver::resolve(&backend, &identity));
    assert_send(DataResolver::resolve(&backend, "membership"));
    assert_send(backend.check(request));
    assert_send(backend.evaluate(request));
    assert_send(backend.load("session"));
    assert_send(backend.save("session", &session));
    assert_send(backend.delete("session"));
}

#[test]
fn generic_futures_can_be_moved_into_spawned_tasks() {
    let backend = Arc::new(Backend);

    assert_any_authenticator_is_spawnable(backend);
}

#[test]
fn evidence_and_authorization_borrow_application_types() {
    let evidence = Evidence(Account(7));
    let document = Document;
    let action = DocumentAction::Read;
    let context = "tenant";

    let request = AuthorizationRequest::builder()
        .principal(evidence.principal())
        .action(&action)
        .resource(&document)
        .build()
        .with_context(context);

    assert_eq!(request.principal.id(), &7);
    assert!(std::ptr::eq(request.resource, &document));
    assert!(matches!(request.action, DocumentAction::Read));
    assert_eq!(request.context, "tenant");
}

/// A stored record of which `Account` is the security view.
struct AccountRecord {
    account: Account,
    display_name: String,
}

impl Borrow<Account> for AccountRecord {
    fn borrow(&self) -> &Account {
        &self.account
    }
}

/// A session view that shares the record with other requests.
struct SessionView {
    record: Arc<AccountRecord>,
}

impl Borrow<Account> for SessionView {
    fn borrow(&self) -> &Account {
        &self.record.account
    }
}

/// Allows only account 7, so the test sees which principal arrived.
struct OnlySeven;

impl Authorizer<Account, Document> for OnlySeven {
    type Error = Infallible;

    async fn check(
        &self,
        request: AuthorizationRequest<'_, Account, Document>,
    ) -> Result<Decision, Infallible> {
        Ok(if *request.principal.id() == 7 {
            Decision::Allow
        } else {
            Decision::Deny
        })
    }
}

/// Polls a future that never waits.
fn ready<F: Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());

    match future.as_mut().poll(&mut context) {
        std::task::Poll::Ready(output) => output,
        std::task::Poll::Pending => panic!("the fixture never waits"),
    }
}

#[test]
fn any_view_of_the_principal_reaches_the_authorizer() {
    let record = Arc::new(AccountRecord {
        account: Account(7),
        display_name: "Ada".to_owned(),
    });
    let session = SessionView {
        record: Arc::clone(&record),
    };
    let shared = Arc::new(Account(7));
    let other = Account(8);
    let action = DocumentAction::Read;

    let decide = |request| ready(OnlySeven.check(request)).expect("infallible");

    assert_eq!(record.display_name, "Ada");
    assert_eq!(
        decide(
            AuthorizationRequest::builder()
                .principal(&*record)
                .action(&action)
                .resource(&Document)
                .build()
        ),
        Decision::Allow,
    );
    assert_eq!(
        decide(
            AuthorizationRequest::builder()
                .principal(&session)
                .action(&action)
                .resource(&Document)
                .build()
        ),
        Decision::Allow,
    );
    assert_eq!(
        decide(
            AuthorizationRequest::builder()
                .principal(&shared)
                .action(&action)
                .resource(&Document)
                .build()
        ),
        Decision::Allow,
    );
    assert_eq!(
        decide(
            AuthorizationRequest::builder()
                .principal(&other)
                .action(&action)
                .resource(&Document)
                .build()
        ),
        Decision::Deny,
    );
}

/// A principal whose identifier is a borrowed, unsized `str`.
struct Named(String);

impl Principal for Named {
    type Id = str;

    fn id(&self) -> &str {
        &self.0
    }
}

/// Code that keeps an identifier states the bound it needs at the use site.
fn owned_id<P>(principal: &P) -> <P::Id as ToOwned>::Owned
where
    P: Principal,
    P::Id: ToOwned,
{
    principal.id().to_owned()
}

#[test]
fn principal_ids_may_be_sized_or_unsized() {
    let account = Account(7);
    let named = Named("ada".to_owned());

    assert_eq!(owned_id(&account), 7);
    assert_eq!(owned_id(&named), "ada");
}

#[test]
fn flow_contract_is_available_without_a_runtime_or_implementation() {
    fn accepts_flow<F: AuthenticationFlow>() {
        let _ = flow_future::<F>;
    }

    let _ = accepts_flow::<NeverFlow>;
}

/// An uninhabited fixture that checks flow signatures without implementing a mechanism.
enum NeverFlow {}

impl AuthenticationFlow for NeverFlow {
    type Input = ();
    type State = ();
    type Challenge = ();
    type Output = ();
    type Error = Infallible;

    async fn advance(
        &self,
        _state: Option<()>,
        _input: (),
    ) -> Result<upwell_security_core::FlowResult<(), (), ()>, Infallible> {
        match *self {}
    }
}
