#!/usr/bin/env python3
"""
Hand Tracking Module for Finger Drawing Application

This module uses MediaPipe to detect and track hand/finger movements
from the webcam and provides coordinate data to the Rust GUI.
"""

import cv2
import mediapipe as mp
import numpy as np
import json
import sys
import threading
import queue
import time
from typing import Optional, Tuple, Dict, Any
from dataclasses import dataclass
import logging
import cv2
import mediapipe as mp
import json
import time

DEAD_ZONE = 0.005  # Add this line: 0.5% of screen
ALPHA     = 0.15    # Add this line: smoothing factor (0-1)

# Configure logging
logging.basicConfig(level=logging.INFO, format='%(asctime)s - %(levelname)s - %(message)s')
logger = logging.getLogger(__name__)

@dataclass
class FingerCoordinates:
    """Data class for finger coordinates and tracking state"""
    x: float
    y: float
    is_tracking: bool
    confidence: float
    timestamp: float

class HandTracker:
    """Main hand tracking class using MediaPipe"""
    
    def __init__(self, camera_id: int = 0, detection_confidence: float = 0.7):
        self.camera_id = camera_id
        self.detection_confidence = detection_confidence
        self.tracking_confidence = 0.5
        
        # Initialize MediaPipe
        self.mp_hands = mp.solutions.hands
        self.mp_drawing = mp.solutions.drawing_utils
        self.hands = self.mp_hands.Hands(
            static_image_mode=False,
            max_num_hands=1,
            min_detection_confidence=self.detection_confidence,
            min_tracking_confidence=self.tracking_confidence
        )
        
        # Camera setup
        self.cap = None
        self.frame_width = 320
        self.frame_height = 240
        
        # Tracking state
        self.is_running = False
        self.current_finger_pos = None
        self.tracking_active = False
        self.frame_queue = queue.Queue(maxsize=2)
        self.result_queue = queue.Queue(maxsize=2)
        
        # Performance monitoring
        self.frame_count = 0
        self.fps_start_time = time.time()
        self.current_fps = 0.0
        self._smoothed = None
        
    def initialize_camera(self) -> bool:
        """Initialize camera and set properties"""
        try:
            self.cap = cv2.VideoCapture(self.camera_id)
            if not self.cap.isOpened():
                logger.error(f"Failed to open camera {self.camera_id}")
                return False
                
            # Set camera properties
            self.cap.set(cv2.CAP_PROP_FRAME_WIDTH, self.frame_width)
            self.cap.set(cv2.CAP_PROP_FRAME_HEIGHT, self.frame_height)
            self.cap.set(cv2.CAP_PROP_FPS, 60)
            
            # Verify camera is working
            ret, frame = self.cap.read()
            if not ret or frame is None:
                logger.error("Camera returned empty frame")
                return False
                
            logger.info(f"Camera initialized successfully: {self.frame_width}x{self.frame_height}")
            return True
            
        except Exception as e:
            logger.error(f"Camera initialization error: {e}")
            return False
    
    def detect_finger_tip(self, frame: np.ndarray) -> Optional[FingerCoordinates]:
        """Detect finger tip from camera frame"""
        try:
            # Convert BGR to RGB
            rgb_frame = cv2.cvtColor(frame, cv2.COLOR_BGR2RGB)
            
            # Process the frame
            results = self.hands.process(rgb_frame)
            
            if results.multi_hand_landmarks:
                # Get the first hand
                hand_landmarks = results.multi_hand_landmarks[0]
                
                # Get index finger tip (landmark 8)
                finger_tip = hand_landmarks.landmark[8]
                
                # Calculate normalized coordinates (0-1 range)
                x_norm = finger_tip.x
                y_norm = finger_tip.y
                
                # Calculate confidence based on visibility and other factors
                confidence = self._calculate_confidence(hand_landmarks, finger_tip)
                
                # --- Dead-zone ---
                if self._smoothed is not None:
                    dx = x_norm - self._smoothed[0]
                    dy = y_norm - self._smoothed[1]
                    if abs(dx) < DEAD_ZONE and abs(dy) < DEAD_ZONE:
                        # Movement is too small, return the last smoothed position to hold steady
                        return FingerCoordinates(
                            x=self._smoothed[0],
                            y=self._smoothed[1],
                            is_tracking=True,
                            confidence=confidence,
                            timestamp=time.time()
                        )
                
                # --- Exponential smoothing ---
                if self._smoothed is None:
                    self._smoothed = [x_norm, y_norm]
                else:
                    self._smoothed[0] += ALPHA * (x_norm - self._smoothed[0])
                    self._smoothed[1] += ALPHA * (y_norm - self._smoothed[1])
                
                # Create finger coordinates using the smoothed values
                finger_coords = FingerCoordinates(
                    x=self._smoothed[0],
                    y=self._smoothed[1],
                    is_tracking=True,
                    confidence=confidence,
                    timestamp=time.time()
                )

                self.current_finger_pos = (self._smoothed[0], self._smoothed[1])
                self.tracking_active = True

                return finger_coords
            
            else:
                # No hand detected
                self.tracking_active = False
                self.current_finger_pos = None
                self._smoothed = None
                return FingerCoordinates(
                    x=0.0,
                    y=0.0,
                    is_tracking=False,
                    confidence=0.0,
                    timestamp=time.time()
                )
                
        except Exception as e:
            logger.error(f"Error in finger detection: {e}")
            return FingerCoordinates(
                x=0.0,
                y=0.0,
                is_tracking=False,
                confidence=0.0,
                timestamp=time.time()
            )
    
    def _calculate_confidence(self, hand_landmarks, finger_tip) -> float:
        """Calculate tracking confidence score"""
        try:
            # Base confidence from landmark visibility
            confidence = 1.0 if finger_tip.visibility > 0.5 else 0.7
            
            # Check if finger is clearly extended (not a fist)
            # Compare finger tip with finger PIP joint
            pip_joint = hand_landmarks.landmark[6]  # Index finger PIP
            mcp_joint = hand_landmarks.landmark[5]  # Index finger MCP
            
            # Calculate finger extension
            finger_length = abs(finger_tip.y - mcp_joint.y)
            pip_distance = abs(pip_joint.y - mcp_joint.y)
            
            if finger_length > pip_distance * 1.5:  # Finger is extended
                confidence *= 1.2
            else:
                confidence *= 0.8
                
            return min(confidence, 1.0)
            
        except Exception:
            return 0.5
    
    def update_fps(self):
        """Update FPS counter"""
        self.frame_count += 1
        current_time = time.time()
        
        if current_time - self.fps_start_time >= 1.0:
            self.current_fps = self.frame_count / (current_time - self.fps_start_time)
            self.frame_count = 0
            self.fps_start_time = current_time
    
    def capture_loop(self):
        """Main camera capture loop"""
        while self.is_running:
            try:
                if self.cap and self.cap.isOpened():
                    ret, frame = self.cap.read()
                    if ret and frame is not None:
                        frame = cv2.flip(frame, 1) # Flip horizontally
                        # Add frame to queue (non-blocking)
                        try:
                            self.frame_queue.put_nowait(frame)
                        except queue.Full:
                            # Remove old frame and add new one
                            try:
                                self.frame_queue.get_nowait()
                                self.frame_queue.put_nowait(frame)
                            except queue.Empty:
                                pass
                else:
                    logger.warning("Camera not available")
                    time.sleep(0.1)
                    
            except Exception as e:
                logger.error(f"Capture loop error: {e}")
                time.sleep(0.1)
    
    def processing_loop(self):
        """Main processing loop"""
        while self.is_running:
            try:
                # Get frame from queue
                try:
                    frame = self.frame_queue.get(timeout=0.1)
                except queue.Empty:
                    continue
                
                # Process frame
                finger_coords = self.detect_finger_tip(frame)
                
                # Add result to output queue
                try:
                    self.result_queue.put_nowait(finger_coords)
                except queue.Full:
                    # Remove old result and add new one
                    try:
                        self.result_queue.get_nowait()
                        self.result_queue.put_nowait(finger_coords)
                    except queue.Empty:
                        pass
                
                # Update FPS
                self.update_fps()
                
            except Exception as e:
                logger.error(f"Processing loop error: {e}")
                time.sleep(0.01)
    
    def start_tracking(self) -> bool:
        """Start hand tracking"""
        if not self.initialize_camera():
            return False
            
        self.is_running = True
        
        # Start capture thread
        self.capture_thread = threading.Thread(target=self.capture_loop, daemon=True)
        self.capture_thread.start()
        
        # Start processing thread
        self.processing_thread = threading.Thread(target=self.processing_loop, daemon=True)
        self.processing_thread.start()
        
        logger.info("Hand tracking started")
        return True
    
    def stop_tracking(self):
        """Stop hand tracking"""
        self.is_running = False
        
        # Wait for threads to finish
        if hasattr(self, 'capture_thread'):
            self.capture_thread.join(timeout=1.0)
        if hasattr(self, 'processing_thread'):
            self.processing_thread.join(timeout=1.0)
        
        # Release camera
        if self.cap:
            self.cap.release()
        
        logger.info("Hand tracking stopped")
    
    def get_finger_coordinates(self) -> Optional[FingerCoordinates]:
        """Get latest finger coordinates"""
        try:
            return self.result_queue.get_nowait()
        except queue.Empty:
            return None
    
    def get_tracking_state(self) -> Dict[str, Any]:
        """Get current tracking state"""
        return {
            "is_tracking": self.tracking_active,
            "fps": self.current_fps,
            "frame_size": (self.frame_width, self.frame_height),
            "camera_active": self.cap is not None and self.cap.isOpened()
        }

class HandTrackingServer:
    """Server interface for Rust integration"""
    
    def __init__(self):
        self.tracker = HandTracker()
        self.is_running = False
    
    def start(self) -> bool:
        """Start the hand tracking server"""
        return self.tracker.start_tracking()
    
    def stop(self):
        """Stop the hand tracking server"""
        self.tracker.stop_tracking()
    
    def get_coordinates(self) -> Optional[str]:
        """Get coordinates as JSON string"""
        coords = self.tracker.get_finger_coordinates()
        if coords:
            return json.dumps({
                "x": coords.x,
                "y": coords.y,
                "is_tracking": coords.is_tracking,
                "confidence": coords.confidence,
                "timestamp": coords.timestamp
            })
        return None
    
    def get_status(self) -> str:
        """Get tracking status as JSON"""
        status = self.tracker.get_tracking_state()
        return json.dumps(status)

def main():
    """Main function for standalone testing"""
    print("Finger Tracking Module Test")
    print("=" * 50)
    
    # Create tracker
    tracker = HandTracker()
    
    # Start tracking
    if not tracker.start_tracking():
        print("Failed to start tracking")
        sys.exit(1)
    
    try:
        print("Tracking started. Press Ctrl+C to stop.")
        
        while True:
            # Get coordinates
            coords = tracker.get_finger_coordinates()
            if coords and coords.is_tracking:
                print(f"Finger detected - X: {coords.x:.3f}, Y: {coords.y:.3f}, "
                      f"Confidence: {coords.confidence:.2f}")
            
            # Get status
            status = tracker.get_tracking_state()
            print(f"FPS: {status['fps']:.1f}, Tracking: {status['is_tracking']}")
            
            time.sleep(0.1)
            
    except KeyboardInterrupt:
        print("\nStopping tracking...")
    finally:
        tracker.stop_tracking()
        print("Tracking stopped.")

if __name__ == "__main__":
    main()