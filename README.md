# upwell-security

Composable security contracts for Rust applications, designed for the Upwell ecosystem.
The project currently provides foundational traits only. No authentication flows,
credential verifiers, authorization engines, session backends, or framework adapters
are implemented yet. See [the initial design](https://github.com/upwell-rs/upwell-security/blob/master/docs/architecture.md) and [REF.md](https://github.com/upwell-rs/upwell-security/blob/master/REF.md)
for the direction.

Both crates are pre-1.0: any minor version bump may break the API.

## Role

`upwell-security` is the application-facing facade. Authentication, identity mapping,
authorization, session persistence, and data loading are independent capabilities.
Applications supply their own principals, credentials, evidence, actions, and errors.

## Usage

```toml
[dependencies]
upwell-security = "0.1.0"
```

```rust
use upwell_security::{AuthorizationRequest, Principal, Resource};

/// An application principal.
struct Account(u64);

impl Principal for Account {
    type Id = u64;

    fn id(&self) -> &Self::Id {
        &self.0
    }
}

/// A resource with a typed operation vocabulary.
struct Document;

/// Operations supported by documents.
enum DocumentAction {
    Read,
}

impl Resource for Document {
    type Action = DocumentAction;
}

let account = Account(7);
let document = Document;
let request = AuthorizationRequest::builder()
    .principal(&account)
    .action(&DocumentAction::Read)
    .resource(&document)
    .build();

assert_eq!(request.principal.id(), &7);
```

Requests describe access checks; constructing one does not grant access. An
`Authorizer` evaluates it and returns `Decision::Allow`, `Decision::Deny`, or a
backend error. Callers must require an explicit allow before granting access.

## Internal role

The facade re-exports [upwell-security-core](https://docs.rs/upwell-security-core), the minimal
vocabulary that future mechanism, storage, and framework adapters can build on.
Async contracts return `Send` futures and use static dispatch. Implementations may
use `async fn`; no executor is required merely to depend on either crate.

## Examples

Run these from the workspace root:

```sh
cargo run --example identity --locked
cargo run --example authorization_request --locked
```

[`identity`](https://github.com/upwell-rs/upwell-security/blob/master/examples/identity.rs) shows application-owned user and service
identifiers. [`authorization_request`](https://github.com/upwell-rs/upwell-security/blob/master/examples/authorization_request.rs) borrows
a principal, resource, typed action, and tenant context to describe an access check.
Both use only the standard library and the facade. They establish no authenticated
identity and grant no access.

## Feature flags

None. Both crates currently expose their contracts unconditionally. The only
third-party dependency is [bon](https://docs.rs/bon), which core uses for typed
builders; there is no runtime, HTTP type, or Upwell DI dependency.

Rust 1.88 or newer is required. See [CONTRIBUTING.md](https://github.com/upwell-rs/upwell-security/blob/master/CONTRIBUTING.md) for checks
and trusted publishing setup. Licensed under
[Apache-2.0](https://github.com/upwell-rs/upwell-security/blob/master/LICENSE).
