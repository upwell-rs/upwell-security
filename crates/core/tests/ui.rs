//! Compile-fail checks for type-level guarantees of the contracts.

#[test]
fn authorization_requests_reject_actions_of_another_resource() {
    let cases = trybuild::TestCases::new();

    cases.compile_fail("tests/ui/*.rs");
}
