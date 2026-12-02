# Designing the core traits for `upwell-security`

I think we can build a very flexible security framework in Rust without making the core excessively complicated. The trick is to abstract the capabilities security systems need, rather than abstracting specific security technologies.

For example, OAuth2, LDAP, passkeys, API keys, and Basic authentication shouldn't be special cases that the core understands. They should be implementations or compositions of more fundamental contracts.

One important distinction I'd make from the beginning:

Authentication is a process, authorization is a decision, and permissions are one possible representation of authorization rules.

I'd model all three independently, with optional orchestration between them.

## 1. My proposed core trait architecture

SecurityContext

Trusted identity · authentication state · request-scoped data

Authentication

AuthenticationFlow, Authenticator, CredentialExtractor, IdentityResolver

Authorization

Authorizer, Policy, PolicyCombiner, AuthorizationRequest

Identity & Sessions

Principal, IdentityStore, SessionManager, SessionStore

Permissions & Data

Resource, Permission, DataResolver, RelationshipResolver

Optional framework integration

Upwell DI · components · lifecycle · HTTP/RPC · macros

I would treat these as four independent capability families that share some common abstractions. Not every application needs all four.

For example, an API-key-protected internal service might have no traditional user store or session store, while a permission-checking service might have no login system at all.

## 2. Identity: who or what is authenticated?

I would start by separating identity from principal.

An identity represents something established by an identity provider or authentication mechanism. A principal represents an entity whose access rights can be evaluated.

These aren't always the same.

For example, an OAuth identity might be associated with a local user, while an API key may identify a service account.

### `Principal`

```
pub trait Principal: Send + Sync {
    type Id: Clone + Eq + Send + Sync;

    fn id(&self) -> &Self::Id;
}
```

I would not require fields like email, username, roles, or password hashes.

A principal might be:

```
enum AppPrincipal {
    User(UserId),
    Service(ServiceId),
    Anonymous,
}
```

For a fully generic implementation, some principal types might not have a conventional ID. We could eventually support that through an application-defined identifier or principal reference type.

### `IdentityResolver`

```
pub trait IdentityResolver<I> {
    type Principal: Principal;
    type Error;

    async fn resolve(
        &self,
        identity: &I,
    ) -> Result<Option<Self::Principal>, Self::Error>;
}
```

This allows external identities to map onto application principals without requiring the authentication mechanism to know anything about the application's users.

For example:

```
OAuth2 provider identity
           ↓
     IdentityResolver
           ↓
    Local AppPrincipal
```

An LDAP implementation could resolve a directory account to the same application principal type.

### `IdentityStore`

I'd make identity persistence a separate concern:

```
pub trait IdentityStore {
    type Id;
    type Identity;
    type Error;

    async fn get(
        &self,
        id: &Self::Id,
    ) -> Result<Option<Self::Identity>, Self::Error>;
}
```

This is deliberately read-only. Creating, updating, linking, and unlinking identities should be optional capabilities rather than methods every identity store must support.

This matters for applications using immutable identities, external directory services, or stateless tokens.

## 3. Authentication: don't assume a single request/response

This is one of the most important parts of your design.

A typical Rust authentication trait looks like:

```
async fn authenticate(credentials) -> Result<User, Error>;
```

That works for passwords, API keys, and some token validation scenarios.

But it doesn't represent multi-step authentication particularly well.

Passkeys, OAuth2 authorization code flows, MFA, and external redirects often require stateful interaction before authentication completes.

I would therefore separate single-step credential verification from authentication flows.

### `Authenticator`

```
pub trait Authenticator<C> {
    type Identity;
    type Error;

    async fn authenticate(
        &self,
        credentials: &C,
    ) -> Result<AuthResult<Self::Identity>, Self::Error>;
}
```

```
pub enum AuthResult<I> {
    Authenticated(I),
    Rejected,
}
```

The credential type can be anything:

```
struct PasswordCredentials {
    username: String,
    password: SecretString,
}

struct ApiKeyCredentials {
    key: SecretString,
}

struct BearerCredentials {
    token: SecretString,
}
```

An application could implement multiple `Authenticator<C>` variants for different credentials.

The central security engine wouldn't need to know which authentication method was used.

### `AuthenticationFlow`

For interactive authentication, I'd explore a typed state-machine interface:

```
pub trait AuthenticationFlow {
    type Input;
    type State;
    type Output;
    type Error;

    async fn advance(
        &self,
        state: Option<Self::State>,
        input: Self::Input,
    ) -> Result<
        FlowResult<Self::State, Self::Output>,
        Self::Error,
    >;
}
```

```
pub enum FlowResult<S, O> {
    Continue {
        state: S,
        challenge: Challenge,
    },
    Complete(O),
    Rejected,
}
```

`Challenge` is intentionally conceptual here. I wouldn't immediately make it an enum containing HTTP redirects, WebAuthn options, and OTP prompts, because that would couple the core to specific mechanisms.

It could instead be a flow-specific associated type:

```
pub trait AuthenticationFlow {
    type Input;
    type State;
    type Challenge;
    type Output;
    type Error;

    async fn advance(
        &self,
        state: Option<Self::State>,
        input: Self::Input,
    ) -> Result<
        FlowResult<Self::State, Self::Challenge, Self::Output>,
        Self::Error,
    >;
}
```

That is much more flexible.

An OAuth implementation might emit a redirect challenge, a passkey implementation might emit WebAuthn challenge data, and an MFA flow might emit an OTP prompt.

I would also introduce a separate `FlowStateStore` capability for flows that need persistence between requests, supporting expiry, one-time consumption, and replay prevention.

Important: some protocols require more than this simple state machine—out-of-band approvals, polling, cancellation, or multiple participants. The trait should be treated as a starting point, and mechanisms should be allowed to orchestrate multiple flows rather than being forced into one linear sequence.

## 4. Authentication context: what do we actually know?

I think this deserves a dedicated abstraction rather than putting everything in a `Session`.

Successful authentication tells us more than just which principal is authenticated.

It may also tell us:

- Which authentication mechanism was used.
- Whether MFA was completed.
- When authentication occurred.
- Whether the identity was verified by an external provider.
- Whether the credentials were recently revalidated.
- Whether the caller is acting on behalf of another principal.

I'd model this as an authentication result or evidence object.

```
pub struct Authentication<P> {
    pub principal: P,
    pub assurance: AssuranceLevel,
    pub authenticated_at: SystemTime,
}
```

The actual implementation should probably support application-defined evidence rather than forcing one universal assurance level onto every protocol.

An associated type could provide that flexibility:

```
pub trait AuthenticationEvidence {
    type Principal: Principal;

    fn principal(&self) -> &Self::Principal;
}
```

A more sophisticated application could include credential provenance, verified factors, and token claims without changing the framework.

For authorization, the important thing is that the authentication context is trusted evidence created through a validated authentication process, not arbitrary claims supplied by the caller.

I'd keep the validated context's constructors controlled, especially when using OAuth tokens or externally supplied principal identifiers.

## 5. Sessions: not every authentication needs one

I wouldn't make `Session` mandatory.

For example:

| Authentication mechanism      | Session requirement |
| ----------------------------- | ------------------- |
| Username/password with cookie | Usually useful      |
| API key                       | Not necessarily     |
| JWT bearer authentication     | Not necessarily     |
| OAuth2/OIDC web login         | Often useful        |
| mTLS client authentication    | Not necessarily     |
| Passkey login                 | Often useful        |

Sessions are a capability that can follow authentication, not the foundation of authentication itself.

### `SessionManager`

```
pub trait SessionManager {
    type Principal: Principal;
    type Session;
    type SessionId;
    type Error;

    async fn create(
        &self,
        principal: &Self::Principal,
    ) -> Result<Self::Session, Self::Error>;

    async fn validate(
        &self,
        id: &Self::SessionId,
    ) -> Result<Option<Self::Session>, Self::Error>;

    async fn revoke(
        &self,
        id: &Self::SessionId,
    ) -> Result<(), Self::Error>;
}
```

This is a convenience abstraction for a particular lifecycle. I would not require every security backend to implement it.

For example, JWT verification is better modeled as a credential authenticator unless you're deliberately managing revocation, rotation, and session state.

### `SessionStore`

```
pub trait SessionStore {
    type Id;
    type Session;
    type Error;

    async fn load(
        &self,
        id: &Self::Id,
    ) -> Result<Option<Self::Session>, Self::Error>;

    async fn save(
        &self,
        id: &Self::Id,
        session: &Self::Session,
    ) -> Result<(), Self::Error>;

    async fn delete(
        &self,
        id: &Self::Id,
    ) -> Result<(), Self::Error>;
}
```

I'd keep expiration and atomic consumption/rotation in mind. A production session adapter cannot safely implement every operation as a simple load followed by save, particularly under concurrent requests.

The session manager handles lifecycle rules, while the store provides persistence capabilities.

# 6. Authorization: the main abstraction

This is the part I'd keep closest to our earlier discussion.

The core should know nothing about whether the underlying policy system uses roles, relationships, attributes, explicit permission grants, or an external policy service.

The general authorization question is:

> Can this principal perform this action on this resource under these circumstances?

This principal-action-resource-context model is also the foundation of Cedar's authorization design.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://docs.cedarpolicy.com\&sz=32)

Cedar Policy Language Reference Guide



## `Resource`

I'd associate actions with their resource type to make invalid authorization requests harder to express.

```
pub trait Resource {
    type Action: Send + Sync;
}
```

For example:

```
pub struct Document {
    pub id: DocumentId,
    pub owner: UserId,
}

pub enum DocumentAction {
    Read,
    Edit,
    Delete,
}

impl Resource for Document {
    type Action = DocumentAction;
}
```

Notice that this doesn't force resources to have an ID. Some resources are logical or transient, such as creating a document in a workspace.

For resource-ID-based authorization, we could add another optional trait:

```
pub trait IdentifiedResource: Resource {
    type Id;

    fn id(&self) -> &Self::Id;
}
```

This is useful when the security engine needs to authorize a resource before fetching its full data.

## `AuthorizationRequest`

I would make the request itself strongly typed.

```
pub struct AuthorizationRequest<'a, P, R, C>
where
    R: Resource,
{
    pub principal: &'a P,
    pub action: &'a R::Action,
    pub resource: &'a R,
    pub context: &'a C,
}
```

That gives us strong compile-time guarantees that the action matches the resource.

## `Authorizer`

This is the most important authorization trait.

```
pub trait Authorizer<P, R, C>
where
    R: Resource,
{
    type Error;

    async fn check(
        &self,
        request: AuthorizationRequest<'_, P, R, C>,
    ) -> Result<Decision, Self::Error>;
}
```

An `Authorizer` could be implemented by:

- An RBAC engine.
- A Cedar-based policy engine.
- A Zanzibar-style relationship engine.
- An external permission service.
- A custom Rust policy.
- A composition of multiple authorizers.

This is why I'd make `Authorizer` the public contract rather than `Policy`.

A policy is one way to implement an authorizer. It shouldn't be mandatory.

## `Decision`

I would distinguish two layers of decision-making.

Public authorization decision

```
pub enum Decision {
    Allow,
    Deny,
}
```

Individual policy evaluation

```
pub enum PolicyEffect {
    Permit,
    Forbid,
    NotApplicable,
}
```

The policy engine can combine those effects according to explicit rules to produce the final decision.

For example, Cedar uses a deny-overrides strategy where matching forbid policies override permits and no matching permit defaults to denial.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://docs.cedarpolicy.com\&sz=32)

Cedar Policy Language Reference Guide



I prefer the public decision being binary, even when the internal policy evaluation supports additional states.

Errors must remain distinct from denials, and callers must never accidentally interpret an evaluation failure as permission to proceed.

### `Policy`

```
pub trait Policy<P, R, C>
where
    R: Resource,
{
    type Error;

    async fn evaluate(
        &self,
        request: AuthorizationRequest<'_, P, R, C>,
    ) -> Result<PolicyEffect, Self::Error>;
}
```

A policy might represent ownership, membership, department, group, time-of-day restrictions, or whatever an application needs.

I'd implement policy combinators as concrete types implementing `Policy`, while allowing external authorizers to bypass them entirely.

## 7. Permissions: I wouldn't force permissions onto every resource

This is where I'd introduce an additional optional capability.

In some systems, a permission is simply an action-resource pair. In others, it's a named capability independent of a specific resource.

For example:

```
document:read
document:edit
organization:invite
billing:manage
```

But not every authorization model has meaningful named permissions.

An ABAC system may make authorization decisions entirely from attributes. A relationship-based system may evaluate graph relationships without materializing permissions.

So I'd distinguish a typed permission vocabulary from the general authorization machinery.

### `Permission`

```
pub trait Permission: Send + Sync {
    type Resource: Resource;
}
```

A permission type might look like:

```
pub struct EditDocument;

impl Permission for EditDocument {
    type Resource = Document;
}
```

Or an application could define a permission enum.

However, we already have `Resource::Action`, so we should be careful not to model the same concept twice without a reason.

My inclination would be:

- `Resource::Action` describes an operation being requested.
- `Permission` is an optional, reusable capability or grant defined by a particular permission model.
- `Authorizer` maps requests to decisions, possibly using permissions internally.

This allows both explicit permission grants and policy-based authorization.

### `PermissionStore`

For models that store grants:

```
pub trait PermissionStore<P, M>
where
    M: Permission,
{
    type Error;

    async fn has_permission(
        &self,
        principal: &P,
        permission: &M,
        resource: &M::Resource,
    ) -> Result<bool, Self::Error>;
}
```

I'd treat this as an optional high-level interface, not a universal storage contract.

The actual grant storage may need additional concepts like inheritance, scope, delegation, expiry, or deny grants. Those belong in specific implementations rather than in the minimal `Permission` trait.

## 8. Data fetching: typed, extensible, and reusable

I'd strongly prioritize this one. It's potentially useful to authentication, authorization, identity resolution, and session management.

A password authenticator might need a user record. An authorization policy might need an organization's membership list. A passkey implementation might need registered public keys.

The core should not care which database provides the data.

### `DataResolver`

```
pub trait DataResolver<K> {
    type Value;
    type Error;

    async fn resolve(
        &self,
        key: &K,
    ) -> Result<Option<Self::Value>, Self::Error>;
}
```

For example:

```
pub struct MembershipKey {
    pub user_id: UserId,
    pub organization_id: OrganizationId,
}

impl DataResolver<MembershipKey> for Database {
    type Value = Membership;
    type Error = sqlx::Error;

    async fn resolve(
        &self,
        key: &MembershipKey,
    ) -> Result<Option<Membership>, Self::Error> {
        // ...
    }
}
```

This permits a single backend to support arbitrarily many data types through separate trait implementations.

Importantly, the resolver should not replace specialized interfaces such as `SessionStore`, which has meaningful write and lifecycle semantics.

### Request-scoped resolution

I would also consider an evaluation context that provides access to resolvers.

```
pub trait Resolve<K> {
    type Value;
    type Error;

    async fn resolve(
        &self,
        key: &K,
    ) -> Result<Option<Self::Value>, Self::Error>;
}
```

A policy can declare what data it needs through trait bounds.

```
impl<C> Policy<User, Document, C> for OwnerPolicy
where
    C: Resolve<MembershipKey, Value = Membership>,
{
    // ...
}
```

Here `OwnerPolicy` is just a placeholder name; a membership-based policy would probably be a better example for this particular resolver.

This is also where Upwell's existing resolver architecture becomes relevant. Upwell exposes a `ResolverCtx` and a component-oriented dependency system, so the default-on integration can potentially adapt security resolution requirements to those existing mechanisms rather than introducing competing DI behavior.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://docs.rs\&sz=32)

Rust



I would keep security data resolution and framework dependency resolution conceptually distinct, even when one adapts to the other.

## 9. Additional capabilities I'd want to support

Rather than create dozens of mandatory traits, I'd treat the following as extensions.

| Capability                   | Possible trait           | Why                                         |
| ---------------------------- | ------------------------ | ------------------------------------------- |
| Credential extraction        | `CredentialExtractor<I>` | Read credentials from arbitrary transports  |
| Challenge/state persistence  | `FlowStateStore`         | OAuth, WebAuthn, MFA                        |
| Principal persistence        | `PrincipalStore`         | Read application identities                 |
| Identity linking             | `IdentityLinker`         | Associate external identities with users    |
| Session lifecycle            | `SessionManager`         | Create, validate, revoke                    |
| Session persistence          | `SessionStore`           | Backend-independent storage                 |
| Credential management        | `CredentialStore`        | Register, rotate, revoke credentials        |
| Credential verification      | `Authenticator<C>`       | Verify supplied credentials                 |
| Authentication orchestration | `AuthenticationFlow`     | Multi-step authentication                   |
| Authorization                | `Authorizer<P,R,C>`      | Evaluate access                             |
| Policy evaluation            | `Policy<P,R,C>`          | Composable authorization rules              |
| Permission storage           | `PermissionStore<P,M>`   | Explicit grants                             |
| Relationships                | `RelationshipResolver`   | ReBAC and graph permissions                 |
| Auditing                     | `SecurityEventSink`      | Log authentication and authorization events |
| Data loading                 | `DataResolver<K>`        | Fetch typed application/security data       |
| Tenant resolution            | `TenantResolver`         | Multitenant applications                    |

Some of these could initially be ordinary modules rather than public traits. For example, `RelationshipResolver` might be expressible using the general `DataResolver`, so I would only add it if relationship-specific features such as graph traversal or batched membership queries justify the abstraction.

One additional capability I would seriously consider is a `CredentialIssuer` or `TokenIssuer`. Authentication verifies evidence; token issuance creates new credentials. Keeping these separate is particularly useful for OAuth/OIDC, service tokens, and refresh-token rotation.

# 10. Which traits do you actually need in v0.1?

I'd start with a deliberately small public API.

Recommended first-version trait set

IdentityAuthenticationSessionsAuthorizationData

Principal

Identity

Represents an application entity

AuthenticationEvidence

Identity

Trusted proof of an authentication result

IdentityResolver\<I>

Identity

Maps authenticated identities to principals

Authenticator\<C>

Authentication

Single-step credential verification

AuthenticationFlow

Authentication

Multi-step authentication state machine

SessionStore

Sessions

Pluggable session persistence

Resource

Authorization

Associates valid actions with a resource

Authorizer\<P,R,C>

Authorization

Main authorization interface

Policy\<P,R,C>

Authorization

Composable authorization rule

DataResolver\<K>

Data

Typed data loading

&#x20;Copy selected trait names

I wouldn't make a `SecurityManager` mandatory in this first version. We can introduce a concrete `Security` orchestrator later, once we know how authentication contexts, sessions, and authorizers should compose.

Likewise, I'd defer `PermissionStore`, `PolicyCombiner`, and `RelationshipResolver` until we're building an actual permission strategy and can determine the necessary semantics.

## 11. One change I'd make to the initial examples: separate policies from authorization backends

I think this is an important future-proofing decision.

An `Authorizer` should be able to implement external authorization systems without needing to expose their internal policy language.

A concrete application might use:

```
let authz = CedarAuthorizer::new(...);
```

Or:

```
let authz = RbacAuthorizer::new(...);
```

Or just:

```
let authz = CustomDocumentAuthorizer::new(...);
```

All three should satisfy the same authorization contract.

But only the custom Rust policy implementation needs to implement `Policy`.

This allows you to build a flexible typed policy engine without making that policy engine the mandatory way to implement authorization.

It also creates a nice separation between authorization enforcement and policy administration. Creating roles, changing grants, and updating policy documents are administrative capabilities, not requirements of a read-only authorizer.

## 12. A few fundamental design constraints

Before locking in public traits, I'd account for the following:

- Object safety: Generic and async traits are excellent for static dispatch, but trait objects require deliberate erasure or boxed-future adapters.
- Error semantics: Distinguish invalid credentials, missing data, deny decisions, backend failures, and protocol failures.
- Concurrency: Authentication flow state and session rotation need atomic operations where relevant.
- Transport independence: No HTTP response, redirect, cookie, or header types in foundational traits.
- Trusted context: Application code should not accidentally construct authenticated contexts from unverified identities.
- Batch authorization: Eventually provide checks across collections without requiring one database round-trip per item.
- Protocol extensibility: Some mechanisms, such as OIDC federation or WebAuthn, require protocol-specific functionality that cannot reasonably be expressed entirely through one universal trait.

That final point is important. Supporting literally any authentication mechanism doesn't mean the core needs to express every detail of every protocol. It means new implementations can integrate without modifying the core.

## My preferred developer-facing API

Ultimately, the thing I'd aim for is a simple composition API like:

```
let security = Security::builder()
    .authenticator(api_key_auth)
    .authenticator(password_auth)
    .authorizer(document_authorizer)
    .build()?;
```

And then usage that feels natural:

```
let authentication = security
    .authenticate(credentials)
    .await?;

let authorized = security
    .authorize(
        &authentication,
        DocumentAction::Edit,
        &document,
    )
    .await?;
```

This is a desired API sketch, not a fully specified compilable implementation. In particular, multiple credential types need a dispatch model, and the authorization context and authorizer types need to be connected through generics or a typed registry.

I'd prefer to solve that explicitly rather than hide everything behind `Box<dyn Any>`.

My strongest recommendation is to make `Authenticator`, `AuthenticationFlow`, `Authorizer`, and `DataResolver` the four most important extension contracts. Identity, sessions, permissions, and policy composition can build on those while remaining independently replaceable.

The next design question I'd tackle is how to make multiple heterogeneous authenticators and authorizers coexist in one `Security` instance without losing strict typing. That's the part most likely to determine whether `upwell-security` remains genuinely extensible as it grows.
