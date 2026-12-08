use upwell_security_core::{AuthorizationRequest, Principal, Resource};

struct User(u64);

impl Principal for User {
    type Id = u64;

    fn id(&self) -> &u64 {
        &self.0
    }
}

struct Document;

#[allow(dead_code)]
enum DocumentAction {
    Read,
}

impl Resource for Document {
    type Action = DocumentAction;
}

enum AccountAction {
    Delete,
}

fn main() {
    let _ = AuthorizationRequest::builder()
        .principal(&User(1))
        .action(&AccountAction::Delete)
        .resource(&Document)
        .build();
}
