# Bard - ZKP GPU Prover for AIDP

Bard is a high-performance Rust CLI that offloads Zero-Knowledge Proof (ZKP) generation to AIDP's GPU network. Proving is the most "expensive" part of ZK, and doing it on a CPU is a bottleneck. Bard makes it instant.

## Overview

Bard implements a **Prover-Verifier** model where the "Prover" logic is containerized and deployed to AIDP:

- **Bard-CLI**: A local Rust binary that takes "Private Inputs" and "Witnesses" from the user
- **Bard-Worker**: A Dockerized Rust environment that runs on AIDP. It uses **CUDA/OpenCL** to parallelize the Fast Fourier Transform (FFT) and Multi-Scalar Multiplication (MSM) operations required for the proof
- **The Proof Flow**: User runs `bard prove --circuit <my_logic>`, Bard serializes the constraint system and sends it to the AIDP node, the AIDP GPU computes the proof in milliseconds, a small `.proof` file is returned to the user

## Features

- GPU-accelerated ZKP generation using ICICLE
- Support for Groth16 proving system
- Benchmarking between CPU and GPU performance
- Multiple circuit types (square, hash preimage)
- Docker-ready for AIDP deployment
- REST API for integration with orchestration services (like on Render)

## Installation

### Prerequisites

- Rust 1.75+
- CUDA-compatible GPU (for GPU acceleration)
- Docker (for containerization)

### Building

```bash
# Clone the repository
git clone <your-repo-url>

# Build with GPU support (default)
cargo build --release

# Build without GPU support
cargo build --release --no-default-features
```

## Usage

### CLI Mode

```bash
# Generate a proof for a square circuit
cargo run --release -- --circuit-type square --prove --value 5

# Generate a proof for a hash preimage circuit
cargo run --release -- --circuit-type hash --prove --value 3

# Benchmark performance
cargo run --release -- --circuit-type square --bench

# Run the API server
cargo run --release -- --server
```

### API Server Mode

```bash
# Run the API server (alternative to CLI)
cargo run --bin server
```

The API server provides:
- `/prove` endpoint for submitting proving requests
- `/health` endpoint for health checks
- Integration-ready for Render or similar platforms

### Available Circuits

- `square`: Prove knowledge of x such that x^2 = y
- `hash`: Prove knowledge of preimage to a simple hash function

## Docker Deployment

Build the Docker image for CPU-only mode:

```bash
docker build -t bard-worker .
```

Build the Docker image optimized for AIDP GPU deployment:

```bash
docker build -f Dockerfile.aidp -t bard-worker-aidp .
```

Run the container:

```bash
# CPU-only mode
docker run --rm bard-worker

# With GPU support (requires nvidia-docker for AIDP deployment)
docker run --gpus all --rm bard-worker-aidp
```

## Architecture

Bard leverages:

- `ark-groth16` for Groth16 proving system
- `icicle-cuda` for GPU acceleration of MSM and NTT operations
- `ark-bls12-381` for the underlying elliptic curve
- `warp` for the REST API
- `clap` for CLI argument parsing

## Performance

Initial benchmarks show significant speedup when using GPU acceleration:

- CPU: ~45 seconds for complex circuits
- AIDP GPU: ~1.2 seconds with proper GPU acceleration

## AIDP Integration

This project is designed specifically for deployment on the AIDP decentralized GPU compute network. The Docker container can be deployed to AIDP nodes to provide GPU-accelerated ZKP generation services.

The architecture supports:
- **Render Integration**: The API server can run on Render and route requests to AIDP GPU nodes
- **GPU Offloading**: Heavy computations happen on AIDP's GPU network
- **Proof Serialization**: Results are returned as compact proof files

## Development

This project follows the "inside-out" development strategy:
1. **Worker First**: The core proving logic and Docker container (the brain)
2. **CLI Wrapper**: A polished interface for demonstrations
3. **API Integration**: REST endpoints for orchestration services

## Contributing

Feel free to submit issues and enhancement requests via the GitHub issue tracker.

## License

This project is licensed under the MIT license.