# Default recipe to show available commands
@default:
    just preflight-check

install-dependencies:
    @echo "Installing Rust toolchains and WASM target..."
    rustup target add wasm32-unknown-unknown
    @echo "Installing cargo-leptos and cargo-generate..."
    cargo install cargo-leptos --locked
    @echo "Installing cargo-deny..."
    cargo install cargo-deny --locked
    @echo "Installing cargo-dylint and dylint-link..."
    cargo install cargo-dylint dylint-link
    @echo "Installing cargo-bloat..."
    cargo install cargo-bloat
    @echo "Installing cargo-llvm-cov..."
    cargo install cargo-llvm-cov

deny:
    @echo "Running cargo deny check..."
    cargo deny check

lint:
    @echo "Running cargo clippy..."
    cargo clippy -- -W clippy::all -W clippy::pedantic -W clippy::nursery
    @echo "Running leptos-lints with cargo dylint..."
    cargo dylint --all
    just coverage

fmt:
    @echo "Applying Leptos code formatting..."
    leptosfmt --experimental-tailwind --quiet src
    @echo "Applying Rust code formatting..."
    cargo fmt --all --quiet

bloat:
    @echo "Running cargo bloat..."
    cargo bloat --release --crates

coverage:
    @echo "Generating code coverage report..."
    cargo llvm-cov --workspace --html

preflight-check:
    @echo "Running preflight checks (linting, formatting, tests, coverage, security)..."
    just fmt
    just lint

watch:
    cargo leptos watch

build:
    cargo leptos build --release
