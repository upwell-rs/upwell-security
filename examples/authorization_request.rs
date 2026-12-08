//! Borrow application data to describe an access check without granting access.

use upwell_security::{AuthorizationRequest, Principal, Resource};

/// An application principal.
struct Account(u64);

impl Principal for Account {
    type Id = u64;

    fn id(&self) -> &Self::Id {
        &self.0
    }
}

/// A document belonging to an application tenant.
struct Document {
    id: u64,
    tenant: &'static str,
}

/// The document's supported operations.
#[derive(Debug)]
enum DocumentAction {
    Read,
}

impl Resource for Document {
    type Action = DocumentAction;
}

/// Application data supplied alongside an authorization request.
struct RequestContext {
    tenant: &'static str,
}

fn main() {
    let account = Account(7);
    let document = Document {
        id: 42,
        tenant: "example-org",
    };

    let context = RequestContext {
        tenant: "example-org",
    };

    let request = AuthorizationRequest::builder()
        .principal(&account)
        .action(&DocumentAction::Read)
        .resource(&document)
        .build()
        .with_context(&context);

    println!(
        "Check {:?} on document {} in {} for account {} (request tenant: {})",
        request.action,
        request.resource.id,
        request.resource.tenant,
        request.principal.id(),
        request.context.tenant,
    );
    println!("An Authorizer must evaluate this request before access is granted.");
}
