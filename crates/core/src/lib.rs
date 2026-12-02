//! Transport-independent security contracts with no runtime or framework dependencies.
//!
//! Authentication establishes identities, identity resolution maps them to application
//! principals, and authorization evaluates access. Sessions and data loading are optional
//! capabilities. These contracts use static dispatch and return `Send` futures.

#![doc = include_str!("../README.md")]

pub mod authentication;
pub mod authorization;
pub mod data;
pub mod identity;
pub mod session;

pub use authentication::{AuthResult, AuthenticationFlow, Authenticator, FlowResult};
pub use authorization::{
    AuthorizationRequest, Authorizer, Decision, Policy, PolicyEffect, Resource,
};
pub use data::DataResolver;
pub use identity::{AuthenticationEvidence, IdentityResolver, Principal};
pub use session::SessionStore;
