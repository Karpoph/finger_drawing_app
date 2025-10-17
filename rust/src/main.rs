use eframe::egui;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};
use anyhow::Result;
use tracing::{info, warn, error};
use tracing_subscriber;

mod hand_tracker;
use hand_tracker::{HandTracker, FingerCoordinates};

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Color {
    r: u8,
    g: u8,
    b: u8,
    name: String,
}

impl Color {
    fn new(r: u8, g: u8, b: u8, name: &str) -> Self {
        Self {
            r, g, b,
            name: name.to_string(),
        }
    }

    fn to_array(&self) -> [u8; 3] {
        [self.r, self.g, self.b]
    }

    fn to_rgb_f32(&self) -> [f32; 3] {
        [self.r as f32 / 255.0, self.g as f32 / 255.0, self.b as f32 / 255.0]
    }
}

#[derive(Clone, Debug)]
struct Stroke {
    points: Vec<egui::Pos2>,
    color: Color,
    width: f32,
    timestamp: Instant,
}

#[derive(Clone, Debug)]
struct DrawingCanvas {
    strokes: Vec<Stroke>,
    current_stroke: Option<Stroke>,
    is_drawing: bool,
}

impl DrawingCanvas {
    fn new() -> Self {
        Self {
            strokes: Vec::new(),
            current_stroke: None,
            is_drawing: false,
        }
    }

    fn start_stroke(&mut self, pos: egui::Pos2, color: Color, width: f32) {
        self.is_drawing = true;
        self.current_stroke = Some(Stroke {
            points: vec![pos],
            color,
            width,
            timestamp: Instant::now(),
        });
    }

    fn add_point_to_stroke(&mut self, pos: egui::Pos2) {
        if let Some(ref mut stroke) = self.current_stroke {
            stroke.points.push(pos);
        }
    }

    fn end_stroke(&mut self) {
        if let Some(stroke) = self.current_stroke.take() {
            if stroke.points.len() > 1 {
                self.strokes.push(stroke);
            }
        }
        self.is_drawing = false;
    }

    fn clear(&mut self) {
        self.strokes.clear();
        self.current_stroke = None;
        self.is_drawing = false;
    }

    fn undo(&mut self) {
        if !self.strokes.is_empty() {
            self.strokes.pop();
        }
    }
}

struct ColorPalette {
    colors: Vec<Color>,
    selected_color: usize,
    color_size: egui::Vec2,
    spacing: f32,
}

impl ColorPalette {
    fn new() -> Self {
        let colors = vec![
            Color::new(0, 0, 0, "Black"),
            Color::new(255, 255, 255, "White"),
            Color::new(255, 0, 0, "Red"),
            Color::new(0, 255, 0, "Green"),
            Color::new(0, 0, 255, "Blue"),
            Color::new(255, 255, 0, "Yellow"),
            Color::new(255, 0, 255, "Magenta"),
            Color::new(0, 255, 255, "Cyan"),
            Color::new(255, 165, 0, "Orange"),
            Color::new(128, 0, 128, "Purple"),
            Color::new(255, 192, 203, "Pink"),
            Color::new(139, 69, 19, "Brown"),
        ];

        Self {
            colors,
            selected_color: 0,
            color_size: egui::Vec2::new(30.0, 30.0),
            spacing: 5.0,
        }
    }

    fn get_selected_color(&self) -> &Color {
        &self.colors[self.selected_color]
    }

    fn select_color_at(&mut self, pos: egui::Pos2, palette_rect: egui::Rect) -> bool {
        if !palette_rect.contains(pos) {
            return false;
        }

        let local_pos = pos - palette_rect.min;
        let cols = 3; // 3 colors per row
        let col = (local_pos.x / (self.color_size.x + self.spacing)) as usize;
        let row = (local_pos.y / (self.color_size.y + self.spacing)) as usize;
        
        if col < cols {
            let index = row * cols + col;
            if index < self.colors.len() {
                self.selected_color = index;
                return true;
            }
        }
        false
    }
}

struct FingerDrawingApp {
    canvas: DrawingCanvas,
    palette: ColorPalette,
    hand_tracker: Arc<Mutex<HandTracker>>,
    finger_pos: Option<egui::Pos2>,
    is_tracking: bool,
    tracking_confidence: f32,
    last_update: Instant,
    show_debug_info: bool,
    brush_size: f32,
    canvas_rect: Option<egui::Rect>,
    palette_rect: Option<egui::Rect>,
    last_raw: Option<egui::Vec2>, // Add this for smoothing
    ema: egui::Vec2,             // Add this for smoothing
}

impl FingerDrawingApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Initialize tracing
        tracing_subscriber::fmt::init();
        
        // Set up egui style
        let mut style = (*cc.egui_ctx.style()).clone();
        style.visuals.window_fill = egui::Color32::from_rgb(240, 240, 240);
        style.visuals.panel_fill = egui::Color32::from_rgb(245, 245, 245);
        cc.egui_ctx.set_style(style);

        // Initialize hand tracker
        let hand_tracker = Arc::new(Mutex::new(HandTracker::new()));
        
        // Start tracking in background thread
        let tracker_clone = Arc::clone(&hand_tracker);
        thread::spawn(move || {
            if let Ok(mut tracker) = tracker_clone.lock() {
                if let Err(e) = tracker.start() {
                    error!("Failed to start hand tracking: {}", e);
                }
            }
        });

        Self {
            canvas: DrawingCanvas::new(),
            palette: ColorPalette::new(),
            hand_tracker,
            finger_pos: None,
            is_tracking: false,
            tracking_confidence: 0.0,
            last_update: Instant::now(),
            show_debug_info: false,
            brush_size: 3.0,
            canvas_rect: None,
            palette_rect: None,
            last_raw: None,        // Add this line
            ema: egui::Vec2::ZERO, // Add this line
        }
    }

    fn update_finger_position(&mut self, ctx: &egui::Context) {
        if let Ok(mut tracker) = self.hand_tracker.lock() {
            if let Some(coords) = tracker.get_coordinates() {
                self.is_tracking = coords.is_tracking;
                self.tracking_confidence = coords.confidence;
                self.last_update = Instant::now();

                if coords.is_tracking {
                    // 1. Clamp and flip normalized coordinates
                    let norm_x = coords.x.clamp(0.0, 1.0);
                    let norm_y = coords.y.clamp(0.0, 1.0);
                    let raw_norm = egui::vec2(norm_x, norm_y);
                
                    // 2. Apply your Rust-side EMA smoothing
                    const RUST_ALPHA: f32 = 0.15; // You can tune this
                    self.ema = self.ema * (1.0 - RUST_ALPHA) + raw_norm * RUST_ALPHA;
                
                    // 3. Map smoothed coordinates to the ENTIRE window
                    let window_rect = ctx.screen_rect();
                    let x = window_rect.min.x + self.ema.x * window_rect.width();
                    let y = window_rect.min.y + self.ema.y * window_rect.height();
                
                    self.finger_pos = Some(egui::Pos2::new(x, y));
                    self.last_raw = Some(raw_norm);
                } else {
                    self.finger_pos = None;
                    self.last_raw = None; // Reset when tracking is lost
                }
            }
        }
    }

    fn handle_finger_input(&mut self, finger_pos: egui::Pos2) {
        let selected_color = self.palette.get_selected_color().clone();
        
        // Check if finger is over canvas
        if let Some(canvas_rect) = self.canvas_rect {
            if canvas_rect.contains(finger_pos) {
                if !self.canvas.is_drawing {
                    self.canvas.start_stroke(finger_pos, selected_color, self.brush_size);
                } else {
                    self.canvas.add_point_to_stroke(finger_pos);
                }
                return;
            }
        }

        // Check if finger is over palette
        if let Some(palette_rect) = self.palette_rect {
            if palette_rect.contains(finger_pos) {
                self.palette.select_color_at(finger_pos, palette_rect);
                
                // End any ongoing drawing
                if self.canvas.is_drawing {
                    self.canvas.end_stroke();
                }
                return;
            }
        }

        // Finger is not over any active area
        if self.canvas.is_drawing {
            self.canvas.end_stroke();
        }
    }
}

impl eframe::App for FingerDrawingApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Update finger position from hand tracker
        self.update_finger_position(ctx);

        // Handle finger input
        if let Some(finger_pos) = self.finger_pos {
            self.handle_finger_input(finger_pos);
        } else if self.canvas.is_drawing {
            // Lost tracking - end current stroke
            self.canvas.end_stroke();
        }

        // Main window
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🎨 Finger Drawing Application");
            ui.label("Move your finger to draw on the canvas. Hover over colors to select them.");
            
            ui.separator();

            // Top controls
            ui.horizontal(|ui| {
                if ui.button("🗑️ Clear Canvas").clicked() {
                    self.canvas.clear();
                }
                
                if ui.button("↶ Undo").clicked() {
                    self.canvas.undo();
                }
                
                ui.add(egui::Slider::new(&mut self.brush_size, 1.0..=10.0).text("Brush Size"));
                
                if ui.button("ℹ️ Debug Info").clicked() {
                    self.show_debug_info = !self.show_debug_info;
                }
            });

            ui.separator();

            // Main drawing area with palette
            egui::Frame::canvas(ui.style()).show(ui, |ui| {
                let available_size = ui.available_size();
                
                // Create horizontal layout for canvas and palette
                ui.horizontal(|ui| {
                    // Drawing canvas
                    let canvas_response = ui.allocate_response(
                        egui::Vec2::new(available_size.x - 150.0, available_size.y - 100.0),
                        egui::Sense::hover()
                    );
                    
                    self.canvas_rect = Some(canvas_response.rect);
                    
                    // Draw canvas background
                    let canvas_rect = canvas_response.rect;
                    let painter = ui.painter_at(canvas_rect);
                    painter.rect_filled(canvas_rect, 0.0, egui::Color32::WHITE);
                    painter.rect_stroke(canvas_rect, 0.0, (1.0, egui::Color32::GRAY));

                    // Draw all strokes
                    for stroke in &self.canvas.strokes {
                        if stroke.points.len() > 1 {
                            let color = egui::Color32::from_rgb(
                                stroke.color.r, 
                                stroke.color.g, 
                                stroke.color.b
                            );
                            
                            for i in 1..stroke.points.len() {
                                let start = stroke.points[i - 1];
                                let end = stroke.points[i];
                                painter.line_segment([start, end], (stroke.width, color));
                            }
                        }
                    }

                    // Draw current stroke
                    if let Some(ref stroke) = self.canvas.current_stroke {
                        if stroke.points.len() > 1 {
                            let color = egui::Color32::from_rgb(
                                stroke.color.r, 
                                stroke.color.g, 
                                stroke.color.b
                            );
                            
                            for i in 1..stroke.points.len() {
                                let start = stroke.points[i - 1];
                                let end = stroke.points[i];
                                painter.line_segment([start, end], (stroke.width, color));
                            }
                        }
                    }

                    // Draw finger cursor
                    if let Some(finger_pos) = self.finger_pos {
                        let cursor_color = if self.is_tracking {
                            egui::Color32::from_rgb(255, 0, 0) // Red when tracking
                        } else {
                            egui::Color32::from_rgb(128, 128, 128) // Gray when not tracking
                        };
                        
                        painter.circle_filled(finger_pos, 8.0, cursor_color);
                        painter.circle_stroke(finger_pos, 12.0, (2.0, egui::Color32::BLACK));
                    }

                    // Color palette
                    ui.vertical(|ui| {
                        ui.label("Colors:");
                        
                        let palette_response = ui.allocate_response(
                            egui::Vec2::new(120.0, 400.0),
                            egui::Sense::hover()
                        );
                        
                        self.palette_rect = Some(palette_response.rect);
                        
                        // Draw palette background
                        let palette_rect = palette_response.rect;
                        let painter = ui.painter_at(palette_rect);
                        painter.rect_filled(palette_rect, 5.0, egui::Color32::from_gray(220));
                        painter.rect_stroke(palette_rect, 5.0, (1.0, egui::Color32::GRAY));

                        // Draw color squares
                        let mut current_pos = palette_rect.min + egui::Vec2::new(10.0, 10.0);
                        let cols = 3;
                        
                        for (i, color) in self.palette.colors.iter().enumerate() {
                            let color_rect = egui::Rect::from_min_size(
                                current_pos,
                                self.palette.color_size
                            );
                            
                            let color32 = egui::Color32::from_rgb(color.r, color.g, color.b);
                            painter.rect_filled(color_rect, 3.0, color32);
                            
                            // Highlight selected color
                            if i == self.palette.selected_color {
                                painter.rect_stroke(color_rect, 3.0, (3.0, egui::Color32::BLACK));
                            } else {
                                painter.rect_stroke(color_rect, 3.0, (1.0, egui::Color32::GRAY));
                            }
                            
                            // Update position for next color
                            if (i + 1) % cols == 0 {
                                current_pos.x = palette_rect.min.x + 10.0;
                                current_pos.y += self.palette.color_size.y + self.palette.spacing;
                            } else {
                                current_pos.x += self.palette.color_size.x + self.palette.spacing;
                            }
                        }

                        // Show selected color
                        ui.add_space(20.0);
                        let selected = self.palette.get_selected_color();
                        ui.label(format!("Selected: {}", selected.name));
                        
                        let color_preview = ui.allocate_response(egui::Vec2::new(80.0, 40.0), egui::Sense::hover());
                        let painter = ui.painter_at(color_preview.rect);
                        painter.rect_filled(
                            color_preview.rect, 
                            5.0, 
                            egui::Color32::from_rgb(selected.r, selected.g, selected.b)
                        );
                        painter.rect_stroke(color_preview.rect, 5.0, (2.0, egui::Color32::BLACK));
                    });
                });
            });

            // Debug information
            if self.show_debug_info {
                ui.separator();
                ui.collapsing("Debug Information", |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Tracking Status:");
                        if self.is_tracking {
                            ui.colored_label(egui::Color32::GREEN, "✓ Active");
                        } else {
                            ui.colored_label(egui::Color32::RED, "✗ Inactive");
                        }
                    });
                    
                    ui.label(format!("Confidence: {:.2}", self.tracking_confidence * 100.0));
                    ui.label(format!("Last Update: {:?} ago", self.last_update.elapsed()));
                    ui.label(format!("Brush Size: {:.1}px", self.brush_size));
                    ui.label(format!("Strokes: {}", self.canvas.strokes.len()));
                    
                    if let Some(pos) = self.finger_pos {
                        ui.label(format!("Finger Position: ({:.1}, {:.1})", pos.x, pos.y));
                    } else {
                        ui.label("Finger Position: None");
                    }
                    
                    if self.canvas.is_drawing {
                        ui.colored_label(egui::Color32::GREEN, "Drawing: Active");
                    } else {
                        ui.label("Drawing: Inactive");
                    }
                });
            }
        });

        // Request continuous update for real-time tracking
        ctx.request_repaint_after(Duration::from_millis(16)); // ~60 FPS
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // Clean up hand tracker
        if let Ok(mut tracker) = self.hand_tracker.lock() {
            tracker.stop();
        }
    }
}

fn main() -> eframe::Result<()> {   // <- use eframe’s own result type
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0])
            .with_title("Finger Drawing Application")
            .with_icon(
                eframe::icon_data::from_png_bytes(&include_bytes!("../assets/icon.png")[..])
                    .expect("Failed to load icon")
            ),
        ..Default::default()
    };

    eframe::run_native(
        "Finger Drawing Application",
        options,
        Box::new(|cc| Box::new(FingerDrawingApp::new(cc))),
    )?;

    Ok(())
}