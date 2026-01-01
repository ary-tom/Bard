# Bard ZKP GPU Prover - Makefile

.PHONY: build test run-cli run-api docker-build docker-run help

help: ## Show this help
	@echo "Bard - ZKP GPU Prover for AIDP"
	@echo ""
	@echo "Usage:"
	@echo "  make build     - Build the project"
	@echo "  make test      - Run tests"
	@echo "  make run-cli   - Run CLI mode benchmarking"
	@echo "  make run-api   - Run API server mode"
	@echo "  make docker    - Build Docker image"
	@echo "  make demo      - Run full demonstration"

build: ## Build the project
	cargo build --no-default-features

test: ## Run tests
	cargo test --no-default-features

run-cli: ## Run CLI mode with benchmarking
	cargo run --bin Bard --no-default-features -- --circuit-type square --bench

run-api: ## Run API server mode
	cargo run --bin server --no-default-features

docker: ## Build Docker image for CPU-only mode
	docker build -t bard-worker .

docker-aidp: ## Build Docker image optimized for AIDP GPU deployment
	docker build -f Dockerfile.aidp -t bard-worker-aidp .

demo: ## Run full demonstration
	@echo "Running Bard demonstration..."
	@echo "1. Building project..."
	cargo build --no-default-features
	@echo "\n2. Running tests..."
	cargo test --no-default-features
	@echo "\n3. Running benchmark..."
	cargo run --bin Bard --no-default-features -- --circuit-type square --bench
	@echo "\n4. Demo complete! Ready for AIDP deployment."

clean: ## Clean build artifacts
	cargo clean

fmt: ## Format code
	cargo fmt

lint: ## Lint code
	cargo clippy --no-default-features

# For AIDP deployment
deploy-docker: docker ## Build and prepare for AIDP deployment
	@echo "Docker image ready for AIDP deployment: bard-worker"
	@docker images | grep bard-worker

# For development
dev: ## Build and run in development mode
	cargo run --bin Bard --no-default-features -- --circuit-type square --prove --value 5