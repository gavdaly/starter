<picture>
    <source srcset="https://raw.githubusercontent.com/leptos-rs/leptos/main/docs/logos/Leptos_logo_Solid_White.svg" media="(prefers-color-scheme: dark)">
    <img src="https://raw.githubusercontent.com/leptos-rs/leptos/main/docs/logos/Leptos_logo_RGB.svg" alt="Leptos Logo">
</picture>

# Leptos Axum Starter Template

This is a template for use with the [Leptos](https://github.com/leptos-rs/leptos) web framework and the [cargo-leptos](https://github.com/akesson/cargo-leptos) tool using [Axum](https://github.com/tokio-rs/axum).

## Creating your template repo

If you don't have `cargo-leptos` installed you can install it with

```bash
cargo install cargo-leptos --locked
```

Then run
```bash
cargo leptos new --git https://github.com/leptos-rs/start-axum
```

to generate a new project template.

```bash
cd starter
```

to go to your newly created project.
Feel free to explore the project structure, but the best place to start with your application code is in `src/app.rs`.
Additionally, Cargo.toml may need updating as new versions of the dependencies are released, especially if things are not working after a `cargo update`.

## Running your project

This project uses `just` for common development tasks. If you don't have `just` installed, you can install it via `cargo install just`.

To see all available commands, run:
```bash
just
```

To run the project in development mode with live-reloading:
```bash
just watch
```

## Installing Additional Tools

This project requires a few additional tools. You can install them using the `just install-tools` command, or manually:

1. `rustup target add wasm32-unknown-unknown` - add the ability to compile Rust to WebAssembly
2. `cargo install cargo-generate` - install `cargo-generate` binary
3. `cargo install cargo-deny` - install `cargo-deny` for dependency auditing
4. `cargo install cargo-audit` - install `cargo-audit` for vulnerability auditing
4. `npm install -g sass` - install `dart-sass`
5. `cargo install leptosfmt` - install `leptosfmt` for Leptos code formatting
6. `cargo install cargo-bloat` - install `cargo-bloat` for binary size analysis
7. `cargo install flamegraph` - install `flamegraph` for performance profiling
8. `cargo install cargo-llvm-cov` - install `cargo-llvm-cov` for code coverage
9. `cargo install cargo-dylint dylint-link` - install `cargo-dylint` and `dylint-link` for running custom lints like `leptos-lints`


## Compiling for Release
```bash
cargo leptos build --release
```

Will generate your server binary in target/release and your site package in target/site

## Development Tools and Quality Checks

To run a comprehensive preflight check (including linting, formatting, tests, coverage, and security checks):
```bash
just preflight-check
```

This project uses various tools to ensure code quality, security, and performance.

To check binary size with `cargo-bloat`:
```bash
just bloat-check
```

To generate a flamegraph with `cargo flamegraph` (requires a specific binary to be run, e.g., `just flamegraph-generate --bin <binary_name>`):
```bash
just flamegraph-generate
```

To generate a code coverage report with `cargo llvm-cov`:
```bash
just coverage-generate
```

This project uses `cargo-deny` to check for common security vulnerabilities, license compliance, and other dependency-related issues. It also uses `cargo-audit` to audit dependencies for known security vulnerabilities.

To run the `cargo-deny` checks:
```bash
just deny-check
```

To run the `cargo-audit` checks:
```bash
just audit-check
```

To run the `cargo clippy` checks (linting):
```bash
just lint-check
```

To run `leptos-lints` checks (requires `cargo-dylint` and configuration in `Cargo.toml`):
```bash
just leptos-lints-check
```

To check Rust code formatting with `cargo fmt`:
```bash
just fmt-check
```

To apply Rust code formatting with `cargo fmt`:
```bash
just fmt-apply
```

To check Leptos code formatting with `leptosfmt`:
```bash
just leptosfmt-check
```

To apply Leptos code formatting with `leptosfmt`:
```bash
just leptosfmt-apply
```

## Testing Your Project
```bash
cargo leptos end-to-end
```

```bash
cargo leptos end-to-end --release
```

Cargo-leptos uses Playwright as the end-to-end test tool.
Tests are located in end2end/tests directory.

## Executing a Server on a Remote Machine Without the Toolchain
After running a `cargo leptos build --release` the minimum files needed are:

1. The server binary located in `target/server/release`
2. The `site` directory and all files within located in `target/site`

Copy these files to your remote server. The directory structure should be:
```text
starter
site/
```
Set the following environment variables (updating for your project as needed):
```sh
export LEPTOS_OUTPUT_NAME="starter"
export LEPTOS_SITE_ROOT="site"
export LEPTOS_SITE_PKG_DIR="pkg"
export LEPTOS_SITE_ADDR="127.0.0.1:3000"
export LEPTOS_RELOAD_PORT="3001"
```
Finally, run the server binary.

## Licensing

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.
