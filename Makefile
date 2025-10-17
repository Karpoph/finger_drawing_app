# Makefile for Finger Drawing Application

.PHONY: help setup-python setup-rust build run test clean install-dev

# Default target
help:
	@echo "Finger Drawing Application - Build Commands"
	@echo "=========================================="
	@echo ""
	@echo "Available targets:"
	@echo "  help         - Show this help message"
	@echo "  setup        - Set up both Python and Rust environments"
	@echo "  setup-python - Install Python dependencies"
	@echo "  setup-rust   - Build Rust application"
	@echo "  build        - Build the complete application"
	@echo "  run          - Run the application"
	@echo "  test         - Run tests"
	@echo "  clean        - Clean build artifacts"
	@echo "  install-dev  - Install development dependencies"
	@echo ""
	@echo "Usage:"
	@echo "  make setup    # Set up everything"
	@echo "  make run      # Run the application"

# Setup Python environment
setup-python:
	@echo "Setting up Python environment..."
	@cd python && \
	if [ -f requirements.txt ]; then \
		pip install -r requirements.txt; \
	else \
		echo "requirements.txt not found"; \
	fi

# Setup Rust environment
setup-rust:
	@echo "Setting up Rust environment..."
	@cd rust && \
	if [ -f Cargo.toml ]; then \
		cargo build --release; \
	else \
		echo "Cargo.toml not found"; \
	fi

# Complete setup
setup: setup-python setup-rust
	@echo "Environment setup complete!"

# Build application
build: setup
	@echo "Building application..."
	@cd rust && cargo build --release
	@echo "Build complete!"

# Run application
run:
	@echo "Starting Finger Drawing Application..."
	@cd rust && cargo run --release

# Run tests
test:
	@echo "Running Python tests..."
	@cd python && python -m pytest -v
	@echo "Running Rust tests..."
	@cd rust && cargo test

# Clean build artifacts
clean:
	@echo "Cleaning build artifacts..."
	@cd rust && cargo clean
	@cd python && find . -type f -name "*.pyc" -delete
	@cd python && find . -type d -name "__pycache__" -exec rm -rf {} +
	@echo "Clean complete!"

# Install development dependencies
install-dev:
	@echo "Installing development dependencies..."
	@cd python && pip install -r requirements.txt
	@cd python && pip install pytest pytest-cov black flake8 mypy
	@cd rust && cargo install cargo-audit cargo-outdated
	@echo "Development dependencies installed!"

# Format code
format:
	@echo "Formatting Python code..."
	@cd python && black .
	@echo "Formatting Rust code..."
	@cd rust && cargo fmt

# Check code quality
check:
	@echo "Checking Python code..."
	@cd python && flake8 .
	@cd python && mypy .
	@echo "Checking Rust code..."
	@cd rust && cargo clippy -- -D warnings

# Create distribution
dist: build
	@echo "Creating distribution..."
	@mkdir -p dist
	@cp -r rust/target/release/finger-drawing-app dist/
	@cp -r python dist/
	@cp README.md dist/
	@echo "Distribution created in dist/"

# Development server (with auto-reload)
dev:
	@echo "Starting development mode..."
	@cd rust && cargo watch -x 'run --release'

# Performance profiling
profile:
	@echo "Running performance profiling..."
	@cd rust && cargo run --release --features profiling

# Benchmark
benchmark:
	@echo "Running benchmarks..."
	@cd rust && cargo bench

# Documentation
docs:
	@echo "Generating documentation..."
	@cd rust && cargo doc --open
	@cd python && python -m pydoc -b

# Security audit
audit:
	@echo "Running security audit..."
	@cd rust && cargo audit
	@cd python && safety check

# Update dependencies
update:
	@echo "Updating dependencies..."
	@cd rust && cargo update
	@cd python && pip-compile --upgrade requirements.txt

# All-in-one development setup
dev-setup: setup install-dev
	@echo "Development environment ready!"

# CI/CD pipeline simulation
ci: setup test check audit build
	@echo "CI pipeline completed successfully!"