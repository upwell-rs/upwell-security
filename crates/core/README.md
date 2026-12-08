# upwell-security-core

## Role

Vocabulary for security implementations. Authentication establishes
identities, identity resolution maps them to application principals, and authorization
evaluates access. Each capability, including sessions and data loading, is optional:

| Module | Contracts |
| --- | --- |
| `identity` | `Principal`, `AuthenticationEvidence`, `IdentityResolver` |
| `authentication` | `Authenticator`, `AuthenticationFlow`, `AuthResult`, `FlowResult` |
| `authorization` | `Resource`, `AuthorizationRequest`, `Authorizer`, `Policy`, `Decision`, `PolicyEffect` |
| `session` | `SessionStore` |
| `data` | `DataResolver` |

## Usage

Most applications use the [facade](https://docs.rs/upwell-security). Adapter authors can depend
directly on this crate:

```toml
[dependencies]
upwell-security-core = "0.1.0"
```

```rust
use upwell_security_core::DataResolver;

async fn load<R>(resolver: &R, key: &str) -> Result<Option<R::Value>, R::Error>
where
    R: DataResolver<str>,
{
    resolver.resolve(key).await
}
```

## Internal role

Core is the bottom of the dependency graph. It defines contracts and result types,
with no mechanism, policy composition, storage implementation, runtime, transport,
cryptography, or framework integration. Errors remain distinct from rejection,
denial, and missing data. Associated types preserve application-owned schemas.
Every error type implements `std::error::Error` and is `Send + Sync + 'static`, so
adapters can keep it as the source of their own errors.

Authentication evidence is an application trust contract: implementing the trait
does not validate arbitrary claims. Flow state and session records require their
own expiry, replay prevention, and atomic lifecycle rules in future implementations.

## Dependencies and feature flags

The only dependency is [bon](https://docs.rs/bon), which derives the typed
builders. No feature flags. Requires Rust 1.88 or newer. Licensed under Apache-2.0.

This crate is pre-1.0: any minor version bump may break the API.
