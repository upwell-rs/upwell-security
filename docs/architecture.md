# Initial workspace design

The first slice establishes the crate boundaries, contributor tooling, CI, and
extension contracts described in `REF.md`. That document is a direction rather
than a commitment to every proposed abstraction.

The workspace has two publishable crates. `upwell-security-core` owns the shared
vocabulary; its only dependency is `bon`, which derives typed builders such as
`AuthorizationRequest::builder()`. `upwell-security` is the application-facing
facade and re-exports core. Internal dependencies have both paths and versions so
Cargo can publish them. Both crates share Rust 2024, Rust 1.88 as the minimum
supported version, Apache-2.0 licensing, and workspace lint settings.

Alternatives considered were one crate for everything, and separate crates for
each capability family. Keeping the existing facade/core split gives later
adapters a small dependency without creating empty crates or feature switches.
Capability families are modules until actual implementations justify a split.

Core provides `Principal`, `AuthenticationEvidence`, `IdentityResolver`,
`Authenticator`, `AuthenticationFlow`, `Resource`, `Authorizer`, `Policy`,
`SessionStore`, and `DataResolver`. Small result enums distinguish credential
rejection, flow continuation, authorization denial, and policy abstention.
Backend errors remain `Result::Err`; missing records remain `Option::None`.
Every contract's error is `std::error::Error + Send + Sync + 'static`, so adapters
can keep it as the source of their own errors. `Principal::Id` requires only `Eq`,
`Send` and `Sync` and may be unsized; code that stores, hashes or prints identifiers
states that bound where it needs it.

## Request flow

Access checks follow one flow, and the types enforce its order:

1. An `Authenticator` or `AuthenticationFlow` verifies credentials and yields an
   identity. Wrong credentials are `Rejected`, never an anonymous identity.
2. An `IdentityResolver` turns the identity into the application's principal.
   An unknown identity is `None`.
3. The caller builds an `AuthorizationRequest` from the resolved principal (or a
   `Borrow` view of it), the action, the resource and an optional context. The
   request cannot be built from an identifier, so it cannot exist before step 2.
4. An `Authorizer` decides. It may load permission data such as roles, grants or
   relationships, but it never resolves the principal.

A rejection, an unknown principal or a `Deny` stops the flow; only an explicit
`Allow` grants access. Backend failures stay `Err` at every step. Conversions to an
owned principal belong in step 2, and guests are a principal type the application
defines.

Async methods return `impl Future + Send`, and implementations can use `async fn`.
Contracts use static dispatch, application-owned associated types, and borrowed
inputs. They require neither a runtime nor an HTTP framework. Applications and
adapters establish trust; implementing `AuthenticationEvidence` is a semantic
contract, not a type-level proof that credentials were verified.

`AuthenticationFlow` describes a possible interaction but implements no flow.
There are no authenticators, policies, session backends, tokens, credentials,
crypto, middleware, DI adapters, macros, permission strategies, or orchestrators
in this slice. Flow state persistence and session rotation require explicit atomic
semantics in a later design; `SessionStore` alone does not provide those guarantees.

CI follows Upwell's format, Clippy, nextest, and separate doctest conventions,
and runs cargo-deny against the policy in `deny.toml`.
Tests run on Linux, macOS, and Windows; CI also checks the minimum Rust version,
crate builds, documentation, and disabled default features. All tests belong to
one nextest cohort until the suite warrants splitting it. No retries are enabled.

Releases run through release-flow, as in vetter, aquifer and rupa: a release PR
opened by hand on any branch, publishing when a merge changes the version.
Pre-releases publish from release branches; the stable version publishes when a
release branch is squash-merged into `master`. The workspace stays at `0.0.0` until
the first release. `CONTRIBUTING.md` describes the steps and the secrets.
