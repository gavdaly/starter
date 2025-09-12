# Stage 1: Build the Rust application
FROM rust:latest AS builder

WORKDIR /app

# Copy your source code
COPY . .

# Build the release binary
# Use cargo-leptos build --release for Leptos projects
RUN cargo leptos build --release

# Stage 2: Create a minimal runtime image
FROM debian:buster-slim

# Set the working directory
WORKDIR /app

# Copy the built binary from the builder stage
COPY --from=builder /app/target/release/starter .

# Expose the port your application listens on (e.g., 3000)
EXPOSE 3000

# Run the application
CMD ["./starter"]
