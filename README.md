# Finger-Tracking Drawing Application

A cross-platform application that uses your laptop's webcam to track finger movements for drawing on a virtual canvas. Built with Rust for the GUI and performance-critical tasks, and Python for computer vision and hand tracking.

## Features

- **Real-time Hand Tracking**: Uses MediaPipe to detect and track finger movements
- **Virtual Drawing Canvas**: Draw on screen using finger gestures
- **Color Palette**: Select colors by hovering over the palette
- **Cross-platform**: Works on Windows, macOS, and Linux
- **Low Latency**: Optimized for <50ms response time

## Project Structure

```
finger-drawing-app/
├── python/
│   ├── hand_tracking.py   # Python hand tracking module
│   └── requirements.txt   # Python dependencies
├── rust/
│   ├── src/
│   │   ├── main.rs        # Rust GUI and core logic
│   │   └── lib.rs         # PyO3 bindings to Python
│   └── Cargo.toml         # Rust dependencies
└── README.md              # Setup and usage instructions
```

## Technical Stack

### Python (Computer Vision and Hand Tracking)
- **OpenCV (cv2)**: Camera access and image processing
- **MediaPipe**: Robust hand/finger tracking
- **PyO3**: Rust-Python interoperability

### Rust (GUI, Drawing, and Core Logic)
- **egui**: Immediate mode GUI framework
- **PyO3**: Python integration
- **tokio**: Async runtime for real-time processing

## Installation

### Prerequisites
- Rust 1.70+
- Python 3.8+
- Webcam

### Setup Python Environment
```bash
cd python
pip install -r requirements.txt
```

### Setup Rust Environment
```bash
cd rust
cargo build --release
```

## Usage

1. **Start the Application**:
   ```bash
   cd rust
   cargo run --release
   ```

2. **Allow Camera Access**: When prompted, allow the application to access your webcam

3. **Drawing Controls**:
   - Move your index finger to draw on the canvas
   - Hover over color squares to select drawing color
   - The application shows real-time finger position feedback

4. **Canvas Operations**:
   - Drawing happens automatically when your finger is detected
   - Colors can be changed by hovering over the palette
   - The canvas updates in real-time

## Performance Optimization

- **Frame Rate**: Optimized for 30+ FPS
- **Latency**: <50ms finger movement to screen update
- **Memory**: Efficient stroke storage and rendering
- **CPU**: Multi-threaded processing for smooth performance

## Error Handling

The application handles common issues gracefully:
- Camera access failures
- Hand tracking loss
- Communication errors between Rust and Python
- Invalid coordinate data

## Future Enhancements

- [ ] Eraser tool
- [ ] Undo/redo functionality  
- [ ] Save drawings as image files
- [ ] Brush size adjustment
- [ ] Multi-touch support

## Development Notes

This project demonstrates:
- Cross-language integration between Rust and Python
- Real-time computer vision applications
- Immediate mode GUI programming
- Performance-critical code optimization
- Modern async programming patterns

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests if applicable
5. Submit a pull request

## License

MIT License - see LICENSE file for details