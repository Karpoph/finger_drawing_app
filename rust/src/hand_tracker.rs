use pyo3::prelude::*;
//use pyo3::types::PyDict;
use pyo3::types::PyList;
use pyo3::PyResult;
use pyo3::exceptions::PyRuntimeError;
use serde::{Deserialize, Serialize};
//use std::sync::{Arc, Mutex};
//use std::thread;
use std::time::{Duration, Instant};
use anyhow::Result;
use tracing::{info, error};


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FingerCoordinates {
    pub x: f32,
    pub y: f32,
    pub is_tracking: bool,
    pub confidence: f32,
    pub timestamp: f64,
}

impl FingerCoordinates {
    pub fn new(x: f32, y: f32, is_tracking: bool, confidence: f32, timestamp: f64) -> Self {
        Self {
            x,
            y,
            is_tracking,
            confidence,
            timestamp,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackingStatus {
    pub is_tracking: bool,
    pub fps: f32,
    pub frame_size: (u32, u32),
    pub camera_active: bool,
}

pub struct HandTracker {
    python_module: Option<Py<PyModule>>,
    tracker_instance: Option<Py<PyAny>>,
    last_coordinates: Option<FingerCoordinates>,
    last_update: Instant,
    is_initialized: bool,
}

impl HandTracker {
    pub fn new() -> Self {
        Self {
            python_module: None,
            tracker_instance: None,
            last_coordinates: None,
            last_update: Instant::now(),
            is_initialized: false,
        }
    }

    pub fn initialize(&mut self) -> Result<()> {
        if self.is_initialized {
            return Ok(());
        }

        info!("Initializing Python hand tracker...");

        Python::with_gil(|py| -> PyResult<()> {
            // Add the Python module path to sys.path
            let sys = PyModule::import(py, "sys")?;
            let path: &PyList = sys.getattr("path")?.downcast()?; // Correctly identify sys.path as a list

            // Prepend the folders we need
            path.insert(0, "./python")?;     // First try local python/
            path.insert(0, "../python")?;    // Then parent folder
            path.insert(0, "./")?;           // Finally current dir

            // Try to import the hand_tracking module
            match PyModule::import(py, "hand_tracking") {
                Ok(module) => {
                    info!("Successfully imported hand_tracking module");
                    self.python_module = Some(module.into());
                    
                    // Create HandTrackingServer instance
                    if let Some(ref module) = self.python_module {
                        let result: PyResult<Py<PyAny>> = module.call_method0(py, "HandTrackingServer");
                        match result {
                            Ok(instance) => {
                                self.tracker_instance = Some(instance);
                                info!("HandTrackingServer instance created successfully");
                            }
                            Err(e) => {
                                error!("Failed to create HandTrackingServer: {}", e);
                                return Err(PyRuntimeError::new_err(format!("Failed to create HandTrackingServer: {}", e)));
                            }
                        }
                    }
                }
                Err(e) => {
                    error!("Failed to import hand_tracking module: {}", e);
                    return Err(PyRuntimeError::new_err(format!("Failed to import hand_tracking module: {}", e)));
                }
            }

            self.is_initialized = true;
            Ok(())
        }).map_err(|e| anyhow::anyhow!("Python initialization failed: {}", e))?;

        info!("Python hand tracker initialized successfully");
        Ok(())
    }

    pub fn start(&mut self) -> Result<()> {
        if !self.is_initialized {
            self.initialize()?;
        }

        info!("Starting hand tracking...");

        Python::with_gil(|py| -> Result<()> {
            if let Some(ref instance) = self.tracker_instance {
                match instance.call_method0(py, "start") {
                    Ok(result) => {
                        let started: bool = result.extract(py)?;
                        if started {
                            info!("Hand tracking started successfully");
                        } else {
                            error!("Failed to start hand tracking");
                            return Err(anyhow::anyhow!("Failed to start hand tracking"));
                        }
                    }
                    Err(e) => {
                        error!("Error starting hand tracker: {}", e);
                        return Err(anyhow::anyhow!("Error starting hand tracker: {}", e));
                    }
                }
            } else {
                error!("No HandTrackingServer instance available");
                return Err(anyhow::anyhow!("No HandTrackingServer instance available"));
            }

            Ok(())
        })?;

        Ok(())
    }

    pub fn stop(&mut self) {
        info!("Stopping hand tracking...");

        Python::with_gil(|py| {
            if let Some(ref instance) = self.tracker_instance {
                match instance.call_method0(py, "stop") {
                    Ok(_) => info!("Hand tracking stopped successfully"),
                    Err(e) => error!("Error stopping hand tracker: {}", e),
                }
            }
        });

        self.is_initialized = false;
        self.python_module = None;
        self.tracker_instance = None;
    }

    pub fn get_coordinates(&mut self) -> Option<FingerCoordinates> {
        if !self.is_initialized {
            return None;
        }

        Python::with_gil(|py| -> Option<FingerCoordinates> {
            if let Some(ref instance) = self.tracker_instance {
                match instance.call_method0(py, "get_coordinates") {
                    Ok(result) => {
                        let coords_json: Option<String> = result.extract(py).ok()?;
                        
                        if let Some(json_str) = coords_json {
                            match serde_json::from_str::<serde_json::Value>(&json_str) {
                                Ok(json_value) => {
                                    let coords = FingerCoordinates {
                                        x: json_value["x"].as_f64()? as f32,
                                        y: json_value["y"].as_f64()? as f32,
                                        is_tracking: json_value["is_tracking"].as_bool()?,
                                        confidence: json_value["confidence"].as_f64()? as f32,
                                        timestamp: json_value["timestamp"].as_f64()?,
                                    };
                                    
                                    self.last_coordinates = Some(coords.clone());
                                    self.last_update = Instant::now();
                                    Some(coords)
                                }
                                Err(e) => {
                                    error!("Failed to parse coordinates JSON: {}", e);
                                    None
                                }
                            }
                        } else {
                            None
                        }
                    }
                    Err(e) => {
                        error!("Error getting coordinates: {}", e);
                        None
                    }
                }
            } else {
                None
            }
        })
    }

    pub fn get_status(&mut self) -> Option<TrackingStatus> {
        if !self.is_initialized {
            return None;
        }

        Python::with_gil(|py| -> Option<TrackingStatus> {
            if let Some(ref instance) = self.tracker_instance {
                match instance.call_method0(py, "get_status") {
                    Ok(result) => {
                        let status_json: String = result.extract(py).ok()?;
                        
                        match serde_json::from_str::<serde_json::Value>(&status_json) {
                            Ok(json_value) => {
                                let status = TrackingStatus {
                                    is_tracking: json_value["is_tracking"].as_bool()?,
                                    fps: json_value["fps"].as_f64()? as f32,
                                    frame_size: {
                                        let size_array = json_value["frame_size"].as_array()?;
                                        (
                                            size_array[0].as_f64()? as u32,
                                            size_array[1].as_f64()? as u32,
                                        )
                                    },
                                    camera_active: json_value["camera_active"].as_bool()?,
                                };
                                
                                Some(status)
                            }
                            Err(e) => {
                                error!("Failed to parse status JSON: {}", e);
                                None
                            }
                        }
                    }
                    Err(e) => {
                        error!("Error getting status: {}", e);
                        None
                    }
                }
            } else {
                None
            }
        })
    }

    pub fn is_tracking_available(&self) -> bool {
        self.is_initialized && self.tracker_instance.is_some()
    }

    pub fn get_last_update_time(&self) -> Instant {
        self.last_update
    }
}

impl Drop for HandTracker {
    fn drop(&mut self) {
        self.stop();
    }
}

// Fallback implementation for when Python is not available
//#[cfg(not(feature = "python"))]
pub mod fallback {
    use super::*;
    use rand::Rng;

    pub struct FallbackHandTracker {
        last_coordinates: Option<FingerCoordinates>,
        last_update: Instant,
        rng: rand::rngs::ThreadRng,
    }

    impl FallbackHandTracker {
        pub fn new() -> Self {
            Self {
                last_coordinates: None,
                last_update: Instant::now(),
                rng: rand::thread_rng(),
            }
        }

        pub fn start(&mut self) -> Result<()> {
            info!("Using fallback hand tracker (simulated)");
            Ok(())
        }

        pub fn stop(&mut self) {
            info!("Stopping fallback hand tracker");
        }

        pub fn get_coordinates(&mut self) -> Option<FingerCoordinates> {
            // Simulate finger movement
            let now = Instant::now();
            if now.duration_since(self.last_update) > Duration::from_millis(50) {
                let x = self.rng.gen_range(0.0..1.0);
                let y = self.rng.gen_range(0.0..1.0);
                let confidence = self.rng.gen_range(0.7..1.0);
                
                let coords = FingerCoordinates {
                    x,
                    y,
                    is_tracking: true,
                    confidence,
                    timestamp: now.elapsed().as_secs_f64(),
                };
                
                self.last_coordinates = Some(coords.clone());
                self.last_update = now;
                Some(coords)
            } else {
                self.last_coordinates.clone()
            }
        }

        pub fn get_status(&mut self) -> Option<TrackingStatus> {
            Some(TrackingStatus {
                is_tracking: true,
                fps: 30.0,
                frame_size: (640, 480),
                camera_active: true,
            })
        }

        pub fn is_tracking_available(&self) -> bool {
            true
        }

        pub fn get_last_update_time(&self) -> Instant {
            self.last_update
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_finger_coordinates_creation() {
        let coords = FingerCoordinates::new(0.5, 0.5, true, 0.95, 12345.0);
        
        assert_eq!(coords.x, 0.5);
        assert_eq!(coords.y, 0.5);
        assert_eq!(coords.is_tracking, true);
        assert_eq!(coords.confidence, 0.95);
        assert_eq!(coords.timestamp, 12345.0);
    }

    #[test]
    fn test_hand_tracker_initialization() {
        let mut tracker = HandTracker::new();
        
        // Note: This test will fail if Python is not properly set up
        // In a real test environment, you'd want to mock the Python interface
        assert!(!tracker.is_initialized);
    }
}