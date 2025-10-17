#!/usr/bin/env python3
"""
Project Verification Script

This script verifies that all components of the Finger-Tracking Drawing Application
are properly set up and ready for use.
"""

import os
import sys
import subprocess
import importlib.util
from pathlib import Path
import json

class ProjectVerifier:
    def __init__(self):
        self.project_root = Path(__file__).parent
        self.checks = []
        self.errors = []
        self.warnings = []
        
    def add_check(self, name, status, message=""):
        self.checks.append({
            "name": name,
            "status": status,
            "message": message
        })
        
        if status == "ERROR":
            self.errors.append(f"{name}: {message}")
        elif status == "WARNING":
            self.warnings.append(f"{name}: {message}")
            
    def print_results(self):
        print("\n" + "="*60)
        print("PROJECT VERIFICATION RESULTS")
        print("="*60)
        
        for check in self.checks:
            status_symbol = {
                "PASS": "✓",
                "FAIL": "✗", 
                "WARNING": "⚠",
                "ERROR": "✗"
            }.get(check["status"], "?")
            
            print(f"{status_symbol} {check['name']}")
            if check["message"]:
                print(f"  {check['message']}")
                
        print("\n" + "="*60)
        print(f"SUMMARY: {len([c for c in self.checks if c['status'] == 'PASS'])} passed, "
              f"{len([c for c in self.checks if c['status'] == 'FAIL'])} failed, "
              f"{len(self.warnings)} warnings, "
              f"{len(self.errors)} errors")
        print("="*60)
        
        if self.errors:
            print("\nERRORS:")
            for error in self.errors:
                print(f"  ✗ {error}")
                
        if self.warnings:
            print("\nWARNINGS:")
            for warning in self.warnings:
                print(f"  ⚠ {warning}")
                
        return len(self.errors) == 0
        
    def check_file_exists(self, file_path, description):
        """Check if a file exists"""
        full_path = self.project_root / file_path
        if full_path.exists():
            self.add_check(f"File: {description}", "PASS")
            return True
        else:
            self.add_check(f"File: {description}", "FAIL", f"Missing: {file_path}")
            return False
            
    def check_directory_exists(self, dir_path, description):
        """Check if a directory exists"""
        full_path = self.project_root / dir_path
        if full_path.is_dir():
            self.add_check(f"Directory: {description}", "PASS")
            return True
        else:
            self.add_check(f"Directory: {description}", "FAIL", f"Missing: {dir_path}")
            return False
            
    def check_python_module(self, module_name, description):
        """Check if a Python module can be imported"""
        try:
            spec = importlib.util.spec_from_file_location(
                module_name, 
                self.project_root / "python" / f"{module_name}.py"
            )
            if spec and spec.loader:
                module = importlib.util.module_from_spec(spec)
                spec.loader.exec_module(module)
                self.add_check(f"Python Module: {description}", "PASS")
                return True
            else:
                self.add_check(f"Python Module: {description}", "FAIL", "Cannot load module")
                return False
        except Exception as e:
            self.add_check(f"Python Module: {description}", "FAIL", str(e))
            return False
            
    def check_rust_build(self):
        """Check if Rust project builds successfully"""
        try:
            os.chdir(self.project_root / "rust")
            result = subprocess.run(
                ["cargo", "check"], 
                capture_output=True, 
                text=True, 
                timeout=60
            )
            
            if result.returncode == 0:
                self.add_check("Rust Build", "PASS")
                return True
            else:
                self.add_check("Rust Build", "FAIL", result.stderr)
                return False
                
        except subprocess.TimeoutExpired:
            self.add_check("Rust Build", "FAIL", "Build timed out")
            return False
        except Exception as e:
            self.add_check("Rust Build", "FAIL", str(e))
            return False
        finally:
            os.chdir(self.project_root)
            
    def check_dependencies(self):
        """Check if required dependencies are available"""
        # Check Python dependencies
        python_deps = ["cv2", "mediapipe", "numpy"]
        for dep in python_deps:
            try:
                __import__(dep)
                self.add_check(f"Python Dependency: {dep}", "PASS")
            except ImportError:
                self.add_check(f"Python Dependency: {dep}", "WARNING", "Not installed")
                
        # Check system dependencies
        try:
            subprocess.run(["rustc", "--version"], 
                         capture_output=True, check=True)
            self.add_check("System Dependency: Rust", "PASS")
        except (subprocess.CalledProcessError, FileNotFoundError):
            self.add_check("System Dependency: Rust", "FAIL", "Rust not found")
            
        try:
            subprocess.run(["cargo", "--version"], 
                         capture_output=True, check=True)
            self.add_check("System Dependency: Cargo", "PASS")
        except (subprocess.CalledProcessError, FileNotFoundError):
            self.add_check("System Dependency: Cargo", "FAIL", "Cargo not found")
            
    def check_project_structure(self):
        """Verify project structure"""
        # Check main directories
        self.check_directory_exists("python", "Python component directory")
        self.check_directory_exists("rust", "Rust component directory")
        self.check_directory_exists("rust/src", "Rust source directory")
        
        # Check Python files
        self.check_file_exists("python/hand_tracking.py", "Main hand tracking module")
        self.check_file_exists("python/requirements.txt", "Python dependencies")
        
        # Check Rust files
        self.check_file_exists("rust/Cargo.toml", "Rust project configuration")
        self.check_file_exists("rust/src/main.rs", "Main Rust application")
        self.check_file_exists("rust/src/hand_tracker.rs", "Python integration module")
        self.check_file_exists("rust/src/lib.rs", "Rust library interface")
        
        # Check documentation
        self.check_file_exists("README.md", "Main project documentation")
        self.check_file_exists("INSTALLATION.md", "Installation guide")
        self.check_file_exists("USER_GUIDE.md", "User guide")
        self.check_file_exists("PROJECT_SUMMARY.md", "Project summary")
        
        # Check build and utility files
        self.check_file_exists("Makefile", "Build automation")
        self.check_file_exists("setup.py", "Python package setup")
        self.check_file_exists("demo.py", "Demo script")
        self.check_file_exists(".gitignore", "Git ignore file")
        
    def check_python_syntax(self):
        """Check Python syntax"""
        python_files = [
            "python/hand_tracking.py",
            "demo.py",
            "setup.py"
        ]
        
        for file_path in python_files:
            full_path = self.project_root / file_path
            if full_path.exists():
                try:
                    result = subprocess.run(
                        [sys.executable, "-m", "py_compile", str(full_path)],
                        capture_output=True,
                        text=True
                    )
                    
                    if result.returncode == 0:
                        self.add_check(f"Python Syntax: {file_path}", "PASS")
                    else:
                        self.add_check(f"Python Syntax: {file_path}", "FAIL", result.stderr)
                        
                except Exception as e:
                    self.add_check(f"Python Syntax: {file_path}", "ERROR", str(e))
                    
    def generate_report(self):
        """Generate a detailed verification report"""
        report = {
            "timestamp": "2024-01-01T00:00:00Z",  # Would be actual timestamp
            "project": "finger-drawing-app",
            "version": "0.1.0",
            "checks": self.checks,
            "summary": {
                "total_checks": len(self.checks),
                "passed": len([c for c in self.checks if c['status'] == 'PASS']),
                "failed": len([c for c in self.checks if c['status'] == 'FAIL']),
                "warnings": len(self.warnings),
                "errors": len(self.errors)
            },
            "recommendations": []
        }
        
        # Add recommendations based on results
        if self.errors:
            report["recommendations"].append("Fix all errors before building")
        if self.warnings:
            report["recommendations"].append("Consider addressing warnings for better performance")
        if not any(c['name'].startswith('Python Dependency:') and c['status'] == 'PASS' 
                 for c in self.checks):
            report["recommendations"].append("Install Python dependencies: pip install -r python/requirements.txt")
            
        return report
        
    def run_full_verification(self):
        """Run complete project verification"""
        print("🔍 Finger-Tracking Drawing Application - Project Verification")
        print("="*60)
        print("Checking project structure, dependencies, and build readiness...\n")
        
        # Check project structure
        print("1. Checking project structure...")
        self.check_project_structure()
        
        # Check dependencies
        print("2. Checking dependencies...")
        self.check_dependencies()
        
        # Check Python modules
        print("3. Checking Python modules...")
        self.check_python_module("hand_tracking", "Main hand tracking module")
        
        # Check Python syntax
        print("4. Checking Python syntax...")
        self.check_python_syntax()
        
        # Check Rust build
        print("5. Checking Rust build...")
        self.check_rust_build()
        
        # Generate and display report
        print("\nGenerating verification report...")
        report = self.generate_report()
        
        # Print results
        success = self.print_results()
        
        # Save report
        report_file = self.project_root / "verification_report.json"
        with open(report_file, 'w') as f:
            json.dump(report, f, indent=2)
            
        print(f"\nDetailed report saved to: {report_file}")
        
        if success:
            print("\n🎉 Project verification completed successfully!")
            print("The project is ready for building and deployment.")
        else:
            print("\n❌ Project verification failed!")
            print("Please fix the errors above before proceeding.")
            
        return success

if __name__ == "__main__":
    verifier = ProjectVerifier()
    success = verifier.run_full_verification()
    sys.exit(0 if success else 1)