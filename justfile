# List the recipes.
default:
    @just --list

# The full gate.
check: lint test
    cargo fmt --all --check

# Format everything.
fmt:
    cargo fmt --all

# Lint without running tests.
lint:
    cargo clippy --all-targets --all-features --locked -- -D warnings

# All offline tests.
test:
    cargo nextest run --all-features --locked --no-tests=pass
    cargo test --doc --all-features --locked
