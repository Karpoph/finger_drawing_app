#!/usr/bin/env python3
"""
Demo script for the Finger-Tracking Drawing Application

This script provides a quick way to test the application components
and demonstrate the key features.
"""

import os
import sys
import subprocess
import time
import platform
from pathlib import Path

class FingerDrawingDemo:
    def __init__(self):
        self.project_root = Path(__file__).parent
        self.python_dir = self.project_root / "python"
        self.rust_dir = self.project_root / "rust"
        
    def print_header(self, title):
        print(f"\n{'='*60}")
        print(f" {title}")
        print(f"{'='*60}")
        
    def check_python_environment(self):
        """Check Python setup and dependencies"""
        self.print_header("Checking Python Environment")
        
        # Check Python version
        print(f"Python version: {platform.python_version()}")
        
        # Check required packages
        required_packages = [
            "cv2", "mediapipe", "numpy", "pytest"
        ]
        
        print("\nChecking Python dependencies:")
        for package in required_packages:
            try:
                __import__(package)
                print(f"  ✓ {package}")
            except ImportError:
                print(f"  ✗ {package} - NOT INSTALLED")
                
        # Test hand tracking module
        print("\nTesting hand tracking module...")
        try:
            sys.path.insert(0, str(self.python_dir))
            import hand_tracking
            print("  ✓ Hand tracking module loaded successfully")
            
            # Test basic functionality
            tracker = hand_tracking.HandTracker()
            print("  ✓ HandTracker class instantiated")
            
        except Exception as e:
            print(f"  ✗ Error loading hand tracking module: {e}")
            
    def check_rust_environment(self):
        """Check Rust setup and build"""
        self.print_header("Checking Rust Environment")
        
        # Check Rust version
        try:
            result = subprocess.run(["rustc", "--version"], 
                                  capture_output=True, text=True)
            if result.returncode == 0:
                print(f"Rust version: {result.stdout.strip()}")
            else:
                print("✗ Rust not found in PATH")
        except FileNotFoundError:
            print("✗ Rust not installed or not in PATH")
            
        # Check if Cargo.toml exists
        cargo_file = self.rust_dir / "Cargo.toml"
        if cargo_file.exists():
            print("✓ Cargo.toml found")
        else:
            print("✗ Cargo.toml not found")
            
        # Try to build the project
        print("\nAttempting to build Rust project...")
        try:
            os.chdir(self.rust_dir)
            result = subprocess.run(["cargo", "check"], 
                                  capture_output=True, text=True)
            if result.returncode == 0:
                print("✓ Rust project compiles successfully")
            else:
                print(f"✗ Build failed: {result.stderr}")
        except Exception as e:
            print(f"✗ Error building Rust project: {e}")
        finally:
            os.chdir(self.project_root)
            
    def check_camera_access(self):
        """Check camera accessibility"""
        self.print_header("Checking Camera Access")
        
        try:
            import cv2
            cap = cv2.VideoCapture(0)
            
            if cap.isOpened():
                print("✓ Camera accessible")
                
                # Test reading a frame
                ret, frame = cap.read()
                if ret:
                    print(f"✓ Camera working - Frame shape: {frame.shape}")
                else:
                    print("✗ Cannot read frame from camera")
                    
                cap.release()
            else:
                print("✗ Camera not accessible")
                print("  - Check if camera is connected")
                print("  - Check camera permissions")
                print("  - Try closing other camera applications")
                
        except Exception as e:
            print(f"✗ Error accessing camera: {e}")
            
    def run_python_demo(self):
        """Run Python hand tracking demo"""
        self.print_header("Python Hand Tracking Demo")
        
        print("This demo will show finger tracking coordinates.")
        print("Make sure your camera is working and your hand is visible.")
        print("Press Ctrl+C to stop the demo.\n")
        
        try:
            os.chdir(self.python_dir)
            result = subprocess.run([sys.executable, "hand_tracking.py"], 
                                  timeout=10)
            
        except subprocess.TimeoutExpired:
            print("\nDemo completed successfully!")
        except KeyboardInterrupt:
            print("\nDemo interrupted by user.")
        except Exception as e:
            print(f"Error running demo: {e}")
        finally:
            os.chdir(self.project_root)
            
    def create_sample_project(self):
        """Create a sample project structure"""
        self.print_header("Creating Sample Project")
        
        # Create a simple example script
        example_script = """#!/usr/bin/env python3
# Example: Simple finger tracking usage

import sys
import os
sys.path.append('../python')

from hand_tracking import HandTracker
import time

def main():
    tracker = HandTracker()
    
    print("Starting finger tracking...")
    if tracker.start_tracking():
        print("Tracking started! Move your finger to see coordinates.")
        
        try:
            for i in range(50):  # Run for 50 iterations
                coords = tracker.get_finger_coordinates()
                if coords and coords.is_tracking:
                    print(f"Finger: X={coords.x:.3f}, Y={coords.y:.3f}, "
                          f"Confidence={coords.confidence:.2f}")
                else:
                    print("No finger detected")
                    
                time.sleep(0.1)
                
        except KeyboardInterrupt:
            print("\\nStopping...")
        finally:
            tracker.stop_tracking()
    else:
        print("Failed to start tracking")

if __name__ == "__main__":
    main()
"""
        
        # Write example script
        example_file = self.project_root / "example_usage.py"
        with open(example_file, 'w') as f:
            f.write(example_script)
            
        print(f"✓ Created example script: {example_file}")
        print("  Run with: python example_usage.py")
        
    def show_next_steps(self):
        """Show recommended next steps"""
        self.print_header("Next Steps")
        
        print("1. Install dependencies:")
        print("   make setup")
        print()
        print("2. Run the full application:")
        print("   make run")
        print()
        print("3. Try the example script:")
        print("   python example_usage.py")
        print()
        print("4. Read the documentation:")
        print("   - README.md: Project overview")
        print("   - INSTALLATION.md: Detailed setup guide")
        print("   - USER_GUIDE.md: How to use the application")
        print()
        print("5. Development commands:")
        print("   make test     # Run tests")
        print("   make clean    # Clean build artifacts")
        print("   make format   # Format code")
        print("   make check    # Check code quality")
        
    def run_full_demo(self):
        """Run complete demo"""
        print("🏠 Finger-Tracking Drawing Application Demo")
        print("=" * 60)
        print("This demo will check your setup and show you how to use")
        print("the finger-tracking drawing application.")
        print()
        
        self.check_python_environment()
        self.check_rust_environment()
        self.check_camera_access()
        
        # Ask if user wants to run Python demo
        print("\n" + "="*60)
        response = input("Would you like to run the Python hand tracking demo? (y/n): ")
        if response.lower() in ['y', 'yes']:
            self.run_python_demo()
            
        self.create_sample_project()
        self.show_next_steps()
        
        print("\n" + "="*60)
        print("Demo completed! 🎉")
        print("="*60)
        
if __name__ == "__main__":
    demo = FingerDrawingDemo()
    demo.run_full_demo()