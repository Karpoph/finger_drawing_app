# User Guide

## Finger-Tracking Drawing Application

Welcome to the Finger-Tracking Drawing Application! This guide will help you get started with using the application to draw with your finger movements.

## Getting Started

### Launching the Application

1. **From Terminal**:
   ```bash
   cd finger-drawing-app
   make run
   ```

2. **Direct Execution**:
   ```bash
   cd finger-drawing-app/rust
   cargo run --release
   ```

3. **Using Executable** (after building):
   ```bash
   ./finger-drawing-app
   ```

### First Launch

When you first launch the application:

1. **Camera Permission**: Allow the application to access your camera
2. **Loading Screen**: The application will initialize the hand tracking system
3. **Main Interface**: You'll see the drawing canvas and color palette

## Interface Overview

![Application Interface](docs/interface-overview.png)

### Main Components

1. **Drawing Canvas** (Center)
   - Large white area for drawing
   - Responds to finger movements
   - Shows real-time drawing feedback

2. **Color Palette** (Right Side)
   - Grid of color squares
   - Hover to select colors
   - Shows currently selected color

3. **Control Panel** (Top)
   - Clear Canvas button
   - Undo button
   - Brush Size slider
   - Debug Info toggle

4. **Finger Cursor**
   - Red circle when tracking active
   - Gray circle when tracking inactive
   - Shows your finger position

## Using the Application

### Basic Drawing

1. **Position Yourself**:
   - Sit or stand in front of your camera
   - Ensure good lighting on your hands
   - Keep your hand within the camera frame

2. **Start Drawing**:
   - Extend your index finger
   - Move your finger over the canvas area
   - The application will automatically start drawing

3. **Drawing Tips**:
   - Move slowly for smoother lines
   - Keep your finger clearly visible
   - Use natural hand movements

### Selecting Colors

1. **Hover Method**:
   - Move your finger over a color square
   - The color will be automatically selected
   - No clicking required!

2. **Color Palette**:
   - 12 different colors available
   - Primary colors: Red, Green, Blue
   - Secondary colors: Yellow, Cyan, Magenta
   - Additional colors: Orange, Purple, Pink, Brown, Black, White

3. **Visual Feedback**:
   - Selected color is highlighted with a border
   - Color name displayed below palette
   - Color preview shows current selection

### Brush Controls

1. **Brush Size**:
   - Use the slider to adjust brush size (1-10 pixels)
   - Larger sizes for bold strokes
   - Smaller sizes for detailed work

2. **Drawing Actions**:
   - **Clear Canvas**: Removes all drawings
   - **Undo**: Removes the last stroke
   - **Continuous Drawing**: Draws as long as finger is detected

## Advanced Features

### Debug Information

Enable debug mode to see:
- Tracking status (Active/Inactive)
- Confidence level (0-100%)
- Last update timestamp
- Finger coordinates
- Number of strokes
- Drawing state

### Performance Monitoring

The application provides real-time feedback:
- **FPS Counter**: Shows camera frame rate
- **Confidence Meter**: Indicates tracking quality
- **Status Indicators**: Show system health

## Tips for Best Performance

### Camera Setup

1. **Lighting**:
   - Use bright, even lighting
   - Avoid shadows on your hands
   - Natural light works best

2. **Positioning**:
   - Camera at eye level or slightly above
   - Distance: 1-3 feet from camera
   - Clear background behind your hand

3. **Hand Position**:
   - Keep hand within camera frame
   - Avoid covering your hand with sleeves
   - Remove rings or bracelets that might interfere

### Drawing Techniques

1. **Smooth Movements**:
   - Move your finger steadily
   - Avoid jerky or rapid movements
   - Practice controlled gestures

2. **Hand Positioning**:
   - Keep your hand relaxed
   - Point with your index finger
   - Other fingers can be relaxed or in a fist

3. **Canvas Usage**:
   - Use the full canvas area
   - Plan your drawing space
   - Take breaks to avoid fatigue

### Troubleshooting Performance

If you experience lag or poor tracking:

1. **Check Lighting**: Ensure adequate lighting
2. **Adjust Distance**: Move closer or further from camera
3. **Clean Camera Lens**: Remove any smudges or dust
4. **Close Other Apps**: Free up system resources
5. **Restart Application**: Sometimes a fresh start helps

## Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Ctrl+N` | Clear Canvas |
| `Ctrl+Z` | Undo |
| `Ctrl+D` | Toggle Debug Info |
| `Esc` | Exit Application |
| `Space` | Pause/Resume Tracking |

## Saving Your Work

Currently, the application supports:
- Real-time drawing
- Color selection
- Basic canvas operations

**Coming Soon**:
- Save drawings as image files
- Export to PNG, JPG formats
- Drawing gallery
- Share functionality

## Common Issues and Solutions

### "Camera Not Found"

**Problem**: Application can't access camera
**Solutions**:
1. Check if camera is connected
2. Verify camera permissions in system settings
3. Try a different camera if available
4. Restart the application

### "Poor Tracking Quality"

**Problem**: Finger tracking is inaccurate or slow
**Solutions**:
1. Improve lighting conditions
2. Clean camera lens
3. Adjust hand position
4. Check system performance
5. Reduce camera resolution if needed

### "Application Crashes"

**Problem**: Application closes unexpectedly
**Solutions**:
1. Update Python and Rust to latest versions
2. Check system compatibility
3. Verify all dependencies are installed
4. Run with debug mode enabled for more information

### "No Finger Detection"

**Problem**: Hand is visible but not being tracked
**Solutions**:
1. Ensure your index finger is clearly visible
2. Remove any hand coverings (gloves, etc.)
3. Try different hand positions
4. Check if hand is too close or too far from camera

## Best Practices

### For Best Results

1. **Environment Setup**:
   - Use in well-lit room
   - Have a plain background
   - Minimize hand shadows

2. **Drawing Technique**:
   - Start with simple shapes
   - Practice basic movements
   - Build up to complex drawings

3. **System Maintenance**:
   - Keep software updated
   - Regular system restarts
   - Monitor system resources

### Safety Considerations

1. **Eye Safety**:
   - Take regular breaks
   - Avoid staring at screen for too long
   - Follow the 20-20-20 rule

2. **Posture**:
   - Maintain good posture
   - Position screen at eye level
   - Use ergonomic setup

3. **Hand Health**:
   - Avoid repetitive strain
   - Take breaks between sessions
   - Stretch your hands regularly

## Performance Optimization

### System Settings

1. **Camera Settings**:
   - Resolution: 640x480 or 1280x720
   - Frame Rate: 30 FPS
   - Auto-focus: Enabled

2. **Application Settings**:
   - Brush size optimization
   - Tracking sensitivity
   - Performance monitoring

### Hardware Recommendations

For optimal performance:
- **CPU**: Multi-core processor
- **RAM**: 8GB or more
- **Camera**: HD webcam with good low-light performance
- **Storage**: SSD for faster loading

## Future Features

We're continuously improving the application. Coming features include:

- **Multi-touch Support**: Use multiple fingers
- **Gesture Recognition**: Draw shapes with gestures
- **AI-Powered Smoothing**: Automatic line smoothing
- **Collaborative Drawing**: Draw with friends online
- **Advanced Tools**: Eraser, shapes, text
- **Cloud Storage**: Save and sync drawings
- **Mobile Support**: iOS and Android apps

## Getting Help

### Support Channels

1. **Documentation**: Check this guide and README
2. **GitHub Issues**: Report bugs and feature requests
3. **Community Forum**: Ask questions and share tips
4. **Video Tutorials**: Watch guided demonstrations

### Reporting Issues

When reporting problems, include:
- System specifications
- Error messages
- Steps to reproduce
- Screenshots if applicable

## Conclusion

The Finger-Tracking Drawing Application offers an innovative way to create digital art using natural hand movements. With practice and the right setup, you can create amazing drawings without touching your computer!

Remember to:
- Start with simple drawings
- Practice regularly
- Experiment with different techniques
- Have fun and be creative!

For the latest updates and community creations, visit our [website](https://finger-drawing.app) or follow us on social media.

Happy drawing! 🎨✨