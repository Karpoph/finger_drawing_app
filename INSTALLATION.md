# Installation Guide

## Finger-Tracking Drawing Application

This guide will help you install and set up the Finger-Tracking Drawing Application on your system.

## System Requirements

### Minimum Requirements
- **Operating System**: Windows 10, macOS 10.15, or Linux (Ubuntu 18.04+)
- **Processor**: Intel Core i5 or AMD Ryzen 5 (or equivalent)
- **Memory**: 4GB RAM
- **Storage**: 500MB available space
- **Camera**: Built-in or external webcam
- **Python**: 3.8 or higher
- **Rust**: 1.70 or higher

### Recommended Requirements
- **Operating System**: Windows 11, macOS 12, or Linux (Ubuntu 20.04+)
- **Processor**: Intel Core i7 or AMD Ryzen 7 (or equivalent)
- **Memory**: 8GB RAM
- **Storage**: 1GB available space
- **Camera**: HD webcam (720p or higher)
- **Python**: 3.10 or higher
- **Rust**: Latest stable version

## Prerequisites

### 1. Install Python

#### Windows
1. Download Python from [python.org](https://www.python.org/downloads/)
2. Run the installer and check "Add Python to PATH"
3. Verify installation: `python --version`

#### macOS
```bash
# Using Homebrew
brew install python

# Or download from python.org
# Verify installation
python3 --version
```

#### Linux (Ubuntu/Debian)
```bash
sudo apt update
sudo apt install python3 python3-pip
python3 --version
```

### 2. Install Rust

#### All Platforms
```bash
# Install Rust using rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Verify installation
rustc --version
cargo --version
```

### 3. Install System Dependencies

#### Windows
- Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
- Install [Git](https://git-scm.com/download/win)

#### macOS
```bash
# Install Xcode Command Line Tools
xcode-select --install

# Install Homebrew (if not already installed)
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
```

#### Linux (Ubuntu/Debian)
```bash
sudo apt update
sudo apt install build-essential pkg-config libssl-dev git
```

## Installation Steps

### Step 1: Clone the Repository
```bash
git clone https://github.com/finger-drawing-app/finger-drawing-app.git
cd finger-drawing-app
```

### Step 2: Set Up Python Environment
```bash
# Navigate to python directory
cd python

# Create virtual environment (recommended)
python -m venv venv

# Activate virtual environment
# On Windows:
venv\\Scripts\\activate
# On macOS/Linux:
source venv/bin/activate

# Install Python dependencies
pip install -r requirements.txt

# Test the hand tracking module
python hand_tracking.py
```

### Step 3: Set Up Rust Environment
```bash
# Navigate to rust directory
cd ../rust

# Build the Rust application
cargo build --release

# Test the build
cargo run --release -- --help
```

### Step 4: Verify Installation
```bash
# Run the application
cargo run --release

# Or use the Makefile from the root directory
cd ..
make run
```

## Alternative Installation Methods

### Using Makefile (Recommended)
```bash
# Clone and enter the repository
git clone https://github.com/finger-drawing-app/finger-drawing-app.git
cd finger-drawing-app

# Set up everything automatically
make setup

# Run the application
make run
```

### Using setup.py
```bash
# Install Python package
pip install -e .

# Build and run Rust application
cd rust
cargo run --release
```

### Docker Installation (Coming Soon)
```bash
# Build Docker image
docker build -t finger-drawing-app .

# Run Docker container
docker run -it --device=/dev/video0 finger-drawing-app
```

## Troubleshooting

### Common Issues

#### 1. Python Module Import Error
```bash
# Error: "No module named 'hand_tracking'"
# Solution: Set PYTHONPATH
export PYTHONPATH=$PYTHONPATH:./python
```

#### 2. Camera Access Denied
```bash
# Linux: Add user to video group
sudo usermod -a -G video $USER
# Then log out and log back in

# macOS: Grant camera access in System Preferences
# Windows: Allow camera access in Privacy Settings
```

#### 3. PyO3 Compilation Error
```bash
# Ensure Python development headers are installed
# Ubuntu/Debian:
sudo apt install python3-dev

# macOS:
brew install python

# Windows: Ensure Python is installed with development tools
```

#### 4. Performance Issues
```bash
# Reduce camera resolution in hand_tracking.py
# Increase detection confidence threshold
# Close other applications using camera
```

### Platform-Specific Issues

#### Windows
- **Issue**: "VCRUNTIME140.dll not found"
  - **Solution**: Install Visual C++ Redistributable
- **Issue**: Camera not detected
  - **Solution**: Check camera privacy settings, update drivers

#### macOS
- **Issue**: "dyld: Library not loaded"
  - **Solution**: Install Xcode Command Line Tools
- **Issue**: Camera permission denied
  - **Solution**: Grant camera access in System Preferences > Security & Privacy

#### Linux
- **Issue**: "No module named 'cv2'"
  - **Solution**: Install OpenCV dependencies
    ```bash
    sudo apt install python3-opencv
    ```
- **Issue**: "Cannot open camera"
  - **Solution**: Check camera device permissions
    ```bash
    ls -la /dev/video*
    sudo chmod 666 /dev/video0
    ```

## Verification

After installation, verify that everything is working:

1. **Test Python Module**:
```bash
cd python
python -c "import hand_tracking; print('Python module loaded successfully')"
```

2. **Test Rust Build**:
```bash
cd rust
cargo check
```

3. **Test Camera**:
```bash
# Test camera with OpenCV
python -c "import cv2; cap = cv2.VideoCapture(0); print('Camera accessible:', cap.isOpened())"
```

4. **Run Application**:
```bash
# From project root
make run
```

## Next Steps

After successful installation:

1. **Read the User Guide**: See `USER_GUIDE.md` for usage instructions
2. **Check Examples**: Look in the `examples/` directory for sample code
3. **Join Community**: Join our Discord or GitHub Discussions
4. **Report Issues**: Use GitHub Issues for bug reports

## Getting Help

If you encounter issues not covered in this guide:

1. Check the [FAQ](FAQ.md)
2. Search [GitHub Issues](https://github.com/finger-drawing-app/finger-drawing-app/issues)
3. Join our [Discord Community](https://discord.gg/finger-drawing)
4. Create a new issue with:
   - Your operating system and version
   - Python and Rust versions
   - Complete error messages
   - Steps to reproduce the issue

## Uninstallation

To completely remove the application:

```bash
# Remove the cloned directory
cd ..
rm -rf finger-drawing-app

# Remove Python packages
pip uninstall finger-drawing-hand-tracker

# Remove Rust binaries
cargo uninstall finger-drawing-app
```

## License

This project is licensed under the MIT License. See the LICENSE file for details.