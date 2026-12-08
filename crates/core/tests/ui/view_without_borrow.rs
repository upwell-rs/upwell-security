use upwell_security_core::{AuthorizationRequest, Principal, Resource};

struct User(u64);

impl Principal for User {
    type Id = u64;

    fn id(&self) -> &u64 {
        &self.0
    }
}

/// A view that never declared how to borrow a `User`.
struct Account {
    user: User,
}

struct Document;

enum DocumentAction {
    Read,
}

impl Resource for Document {
    type Action = DocumentAction;
}

fn main() {
    let account = Account { user: User(1) };
    let _: AuthorizationRequest<'_, User, Document> = AuthorizationRequest::builder()
        .principal(&account)
        .action(&DocumentAction::Read)
        .resource(&Document)
        .build();
}
