# Use a standard Ubuntu base image with Rust for better compatibility
FROM ubuntu:22.04

# Prevent interactive prompts during package installation
ENV DEBIAN_FRONTEND=noninteractive

# Install system dependencies including build tools
RUN apt-get update && apt-get install -y \
    build-essential \
    curl \
    git \
    libssl-dev \
    pkg-config \
    wget \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Install Rust
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV PATH="/root/.cargo/bin:${PATH}"

# Set working directory
WORKDIR /app

# Copy cargo files first for better caching
COPY Cargo.toml Cargo.lock ./

# Create a dummy main.rs to allow cargo to download dependencies
RUN mkdir -p src && echo "fn main() { println!(\"dummy\"); }" > src/main.rs

# Build dependencies (this will cache them)
RUN cargo build --release --no-default-features && rm src/main.rs

# Now copy the actual source code
COPY src/ src/

# Build the application
RUN cargo build --release --no-default-features

# Set the default command to run the binary
CMD ["./target/release/Bard"]
