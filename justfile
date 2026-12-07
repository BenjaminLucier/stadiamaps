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

# Regenerate src/models/ from the vendored spec. Needs Docker, yq and jq.
generate:
    ./codegen/generate.sh

# Download the latest API spec. Follow with `just generate` and review both diffs.
spec-update:
    curl --fail --silent --show-error --output spec/openapi.yaml https://api.stadiamaps.com/openapi.yaml

# Fail if Stadia Maps has published a different spec from the vendored one.
spec-drift:
    curl --fail --silent --show-error https://api.stadiamaps.com/openapi.yaml | diff -u spec/openapi.yaml -
