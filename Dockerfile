# Stage 1: Build the Rust application
FROM docker.io/library/rust:1.88-slim-bookworm AS builder

WORKDIR /app

# Copy Cargo.toml and Cargo.lock
COPY Cargo.toml Cargo.lock ./

# Install build dependencies (pkg-config and libssl-dev)
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

# Copy the actual source code
COPY src ./src

# Build the application
RUN cargo build --release

# Stage 2: Create the final, minimal image
FROM docker.io/library/debian:bookworm-slim

# Install ca-certificates for HTTPS
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the compiled binary from the builder stage
COPY --from=builder /app/target/release/japanpost_proxy .

# Expose the port the application listens on
EXPOSE 3000

# Run the application
CMD ["./japanpost_proxy"]