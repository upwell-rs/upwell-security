default:
    @just --list

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

clippy:
    cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

build:
    cargo build --workspace --all-targets --all-features --locked

check: fmt-check clippy build
    cargo check --workspace --all-targets --no-default-features --locked
    just docs

docs:
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked

test: test-unit test-doc

test-unit:
    cargo nextest run --workspace --all-features --locked --profile ci

test-doc:
    cargo test --doc --workspace --all-features --locked

test-config:
    cargo nextest show-config version --profile ci
    cargo nextest show-config test-groups --workspace --all-features --locked --profile ci

msrv:
    cargo +1.85.0 check --workspace --all-targets --all-features --locked
