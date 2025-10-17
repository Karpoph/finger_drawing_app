//! Finger Drawing Application - Rust Library
//! 
//! This library provides the core functionality for the finger tracking
//! drawing application, including GUI rendering, coordinate processing,
//! and Python integration.

pub mod hand_tracker;
use tracing::info;

/// Re-export main types for convenience
pub use hand_tracker::{HandTracker, FingerCoordinates, TrackingStatus};

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Initialize the finger tracking library
pub fn initialize() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt::init();
    
    info!("Finger Drawing Application Library v{} initialized", VERSION);
    Ok(())
}

/// Get library information
pub fn get_library_info() -> String {
    format!(
        "Finger Drawing Application Library v{}\n\
         Features:\n\
         - Real-time hand tracking\n\
         - Cross-platform GUI\n\
         - Rust-Python integration\n\
         - Low-latency coordinate processing",
        VERSION
    )
}