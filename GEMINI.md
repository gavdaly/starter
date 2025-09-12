# Project Overview

This project is a starter template for building web applications using the [Leptos](https://github.com/leptos-rs/leptos) web framework, [Axum](https://github.com/tokio-rs/axum) for the backend, and the `cargo-leptos` tool for development and building. It is a Rust-based project designed for full-stack web development, compiling Rust code to WebAssembly for the frontend and running a Rust server with Axum on the backend.

# Building and Running

## Prerequisites

Ensure you have the following tools installed:

```bash
cargo install just
just install-dependencies
```

## Development

To run the project in development mode with live-reloading:

```bash
just watch
```

## Compiling for Release

To build the project for release:

```bash
just build
```

This will generate the server binary in `target/release` and the site package in `target/site`.

## Testing

End-to-end tests are run using `cargo-leptos` and Playwright. Tests are located in the `tests` directory.

To run all tests:

```bash
cargo leptos test
```

# Development Conventions

*   **Language**: Rust
*   **Frameworks**: Leptos (frontend), Axum (backend)
*   **Build Tool**: `cargo-leptos`
*   **Styling**: Use `css`
*   **Testing**: End-to-end tests are handled by `cargo-leptos` using Playwright.
*   **Main Application Code**: The primary application code is located in `src/app.rs`.
*   **Dependency Management**: `Cargo.toml` for Rust dependencies.
*   **Logging**: Uses `tracing` for structured logging on both frontend and backend.
*   **Version Control**: Uses Git for version control.
*   **Versioning**: Follows Semantic Versioning (SemVer) for releases.
*   **Comments**: Prefer doc comments (`///`) over regular comments for explaining functions, structs, and enums. Include examples in doc comments where appropriate. Modules and crates should have inner documentation (`//!`).
*   **Function Design**: Strive for small, well-named functions over long functions with many comments.
*   **Programming Style**: Favor functional programming concepts like iterators and closures over traditional `for` loops where it makes sense.
*   **Licensing**: The template itself is Unlicensed. Users are advised to replace the `LICENSE` file with an appropriate license for their own application.
