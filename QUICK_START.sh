#!/bin/bash

# Quick Start Script for Finger-Tracking Drawing Application

echo "🏠 Finger-Tracking Drawing Application - Quick Start"
echo "=================================================="
echo ""
echo "This script will help you set up and run the application."
echo ""

# Check if Python is installed
if command -v python3 &> /dev/null; then
    echo "✓ Python 3 found: $(python3 --version)"
else
    echo "✗ Python 3 not found. Please install Python 3.8+"
    exit 1
fi

# Check if pip is installed
if command -v pip3 &> /dev/null; then
    echo "✓ pip found"
else
    echo "✗ pip not found. Please install pip"
    exit 1
fi

# Check if Rust is installed
if command -v rustc &> /dev/null; then
    echo "✓ Rust found: $(rustc --version)"
else
    echo "✗ Rust not found. Please install Rust from https://rustup.rs/"
    exit 1
fi

echo ""
echo "1. Installing Python dependencies..."
cd python
pip3 install -r requirements.txt
if [ $? -eq 0 ]; then
    echo "✓ Python dependencies installed successfully"
else
    echo "✗ Failed to install Python dependencies"
    exit 1
fi

echo ""
echo "2. Building Rust application..."
cd ../rust
cargo build --release
if [ $? -eq 0 ]; then
    echo "✓ Rust application built successfully"
else
    echo "✗ Failed to build Rust application"
    exit 1
fi

echo ""
echo "3. Starting the application..."
echo "   - Make sure your webcam is connected and working"
echo "   - Allow camera access when prompted"
echo "   - Move your index finger to start drawing!"
echo ""
echo "Press Ctrl+C to stop the application"
echo ""

cargo run --release

echo ""
echo "Application stopped. Thank you for using Finger-Tracking Drawing Application! 🎨"