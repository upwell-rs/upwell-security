//! Application-owned principal identifiers without a framework user schema.

use upwell_security::Principal;

/// The kinds of entities this application authorizes.
#[derive(Debug, Clone, PartialEq, Eq)]
enum PrincipalId {
    User(u64),
    Service(&'static str),
}

/// A principal whose representation belongs entirely to the application.
struct AppPrincipal {
    id: PrincipalId,
}

impl Principal for AppPrincipal {
    type Id = PrincipalId;

    fn id(&self) -> &Self::Id {
        &self.id
    }
}

fn describe<P: Principal>(principal: &P)
where
    P::Id: std::fmt::Debug,
{
    println!("Principal: {:?}", principal.id());
}

fn main() {
    let user = AppPrincipal {
        id: PrincipalId::User(7),
    };

    let service = AppPrincipal {
        id: PrincipalId::Service("billing-worker"),
    };

    describe(&user);
    describe(&service);
}
