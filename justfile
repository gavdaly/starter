# justfile for Leptos Axum Starter Template

# Default recipe to show available commands
@default:
    @echo "Available commands:"
    @echo "  install-tools      - Install necessary Rust toolchains, cargo-leptos, cargo-generate, and sass."
    @echo "  watch              - Run the project in development mode with live-reloading."
    @echo "  build-release      - Build the project for release."
    @echo "  test-e2e           - Run end-to-end tests."
    @echo "  test-e2e-release   - Run end-to-end tests in release mode."
    @echo "  install-cargo-deny - Install cargo-deny."
    @echo "  deny-check         - Run cargo deny checks."
    @echo "  install-cargo-audit- Install cargo-audit."
    @echo "  audit-check        - Run cargo audit checks for vulnerabilities."
    @echo "  lint-check         - Run cargo clippy checks."
    @echo "  install-dylint     - Install cargo-dylint and dylint-link."
    @echo "  leptos-lints-check - Run leptos-lints checks using cargo dylint."
    @echo "  fmt-check          - Check Rust code formatting."
    @echo "  fmt-apply          - Apply Rust code formatting."
    @echo "  leptosfmt-check    - Check Leptos code formatting."
    @echo "  leptosfmt-apply    - Apply Leptos code formatting."
    @echo "  install-cargo-bloat- Install cargo-bloat."
    @echo "  bloat-check        - Check binary size with cargo-bloat."
    @echo "  install-flamegraph - Install flamegraph."
    @echo "  flamegraph-generate- Generate a flamegraph."
    @echo "  install-llvm-cov   - Install cargo-llvm-cov."
    @echo "  coverage-generate  - Generate code coverage report."
    @echo "  preflight-check    - Run all linting, formatting, tests, and security checks."

install-tools:
    @echo "Installing Rust toolchains and WASM target..."
    rustup target add wasm32-unknown-unknown
    @echo "Installing cargo-leptos and cargo-generate..."
    cargo install cargo-leptos --locked
    cargo install cargo-generate
    @echo "Installing sass..."
    npm install -g sass
    

install-cargo-deny:
    @echo "Installing cargo-deny..."
    cargo install cargo-deny --locked

deny-check:
    @echo "Running cargo deny check..."
    cargo deny check

install-cargo-audit:
    @echo "Installing cargo-audit..."
    cargo install cargo-audit --locked

audit-check:
    @echo "Running cargo audit..."
    cargo audit

lint-check:
    @echo "Running cargo clippy..."
    cargo clippy --workspace -- -D warnings

install-dylint:
    @echo "Installing cargo-dylint and dylint-link..."
    cargo install cargo-dylint dylint-link

leptos-lints-check:
    @echo "Running leptos-lints with cargo dylint..."
    cargo dylint --all

fmt-check:
    @echo "Checking Rust code formatting..."
    cargo fmt --all -- --check

fmt-apply:
    @echo "Applying Rust code formatting..."
    cargo fmt --all

leptosfmt-check:
    @echo "Checking Leptos code formatting..."
    leptosfmt --check

leptosfmt-apply:
    @echo "Applying Leptos code formatting..."
    leptosfmt

install-cargo-bloat:
    @echo "Installing cargo-bloat..."
    cargo install cargo-bloat

bloat-check:
    @echo "Running cargo bloat..."
    cargo bloat --release --crates

install-flamegraph:
    @echo "Installing flamegraph..."
    cargo install flamegraph

flamegraph-generate:
    @echo "Generating flamegraph..."
    cargo flamegraph

install-llvm-cov:
    @echo "Installing cargo-llvm-cov..."
    cargo install cargo-llvm-cov

coverage-generate:
    @echo "Generating code coverage report..."
    cargo llvm-cov --workspace --html

preflight-check:
    @echo "Running preflight checks (linting, formatting, tests, coverage, security)..."
    just lint-check
    just leptos-lints-check
    just fmt-check
    just leptosfmt-check
    just test-e2e
    just coverage-generate
    just deny-check
    just audit-check

watch:
    cargo leptos watch

build-release:
    cargo leptos build --release

test-e2e:
    cargo leptos end-to-end

test-e2e-release:
    cargo leptos end-to-end --release
