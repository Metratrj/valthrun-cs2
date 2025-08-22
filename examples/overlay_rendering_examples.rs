/// Overlay Rendering Examples - Comprehensive ImGui Techniques Demo
/// 
/// This file demonstrates advanced overlay rendering techniques using ImGui.
/// It serves as both a learning resource and a testing ground for different
/// rendering approaches. The examples cover:
/// 
/// - Text rendering with custom styles
/// - Shape drawing (rectangles, circles, lines, polygons)
/// - Window creation and management
/// - Color manipulation and gradients
/// - Draw list operations for custom graphics
/// - Performance optimization techniques
/// - Interactive elements and animations
/// 
/// Each section is self-contained and can be copied into your own enhancements.

use std::time::{Duration, Instant};

use anyhow::Result;
use imgui::{Ui, DrawListMut, Condition, ColorEditFlags, WindowFlags};
use overlay::UnicodeTextRenderer;
use utils_state::StateRegistry;

/// A comprehensive demonstration of overlay rendering techniques
pub struct OverlayRenderingExamples {
    /// Whether the demo is enabled
    enabled: bool,
    
    /// Animation timer for moving elements
    animation_timer: Instant,
    
    /// Demo state for interactive elements
    demo_float: f32,
    demo_color: [f32; 4],
    demo_position: [f32; 2],
    demo_alpha: f32,
    
    /// Which demo section to show
    active_demo: DemoSection,
    
    /// Window flags for demo windows
    window_flags: WindowFlags,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum DemoSection {
    BasicShapes,
    TextRendering,
    AdvancedGraphics,
    Animations,
    InteractiveElements,
    PerformanceOptimized,
}

impl OverlayRenderingExamples {
    pub fn new() -> Self {
        Self {
            enabled: true,
            animation_timer: Instant::now(),
            demo_float: 0.5,
            demo_color: [1.0, 0.0, 0.0, 1.0], // Red
            demo_position: [100.0, 100.0],
            demo_alpha: 1.0,
            active_demo: DemoSection::BasicShapes,
            window_flags: WindowFlags::empty(),
        }
    }
    
    /// Main rendering function - shows all examples based on current selection
    pub fn render(&mut self, ui: &Ui, _states: &StateRegistry, _unicode_text: &UnicodeTextRenderer) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }
        
        // Control window for switching between demos
        self.render_control_window(ui);
        
        // Render the selected demo
        match self.active_demo {
            DemoSection::BasicShapes => self.render_basic_shapes_demo(ui),
            DemoSection::TextRendering => self.render_text_rendering_demo(ui, _unicode_text),
            DemoSection::AdvancedGraphics => self.render_advanced_graphics_demo(ui),
            DemoSection::Animations => self.render_animations_demo(ui),
            DemoSection::InteractiveElements => self.render_interactive_demo(ui),
            DemoSection::PerformanceOptimized => self.render_performance_demo(ui),
        }
        
        Ok(())
    }
    
    /// Control window for selecting which demo to display
    fn render_control_window(&mut self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Overlay Rendering Demo")
            .size([300.0, 250.0], Condition::FirstUseEver)
            .position([10.0, 10.0], Condition::FirstUseEver)
            .flags(self.window_flags)
            .begin()
        {
            ui.text("🎨 Overlay Rendering Examples");
            ui.separator();
            
            // Demo selection buttons
            if ui.button("Basic Shapes") {
                self.active_demo = DemoSection::BasicShapes;
            }
            if ui.button("Text Rendering") {
                self.active_demo = DemoSection::TextRendering;
            }
            if ui.button("Advanced Graphics") {
                self.active_demo = DemoSection::AdvancedGraphics;
            }
            if ui.button("Animations") {
                self.active_demo = DemoSection::Animations;
            }
            if ui.button("Interactive Elements") {
                self.active_demo = DemoSection::InteractiveElements;
            }
            if ui.button("Performance Optimized") {
                self.active_demo = DemoSection::PerformanceOptimized;
            }
            
            ui.separator();
            ui.checkbox("Enabled", &mut self.enabled);
            
            // Window flags controls
            ui.text("Window Options:");
            let mut no_titlebar = self.window_flags.contains(WindowFlags::NO_TITLE_BAR);
            let mut no_resize = self.window_flags.contains(WindowFlags::NO_RESIZE);
            let mut no_move = self.window_flags.contains(WindowFlags::NO_MOVE);
            
            if ui.checkbox("No Title Bar", &mut no_titlebar) {
                self.window_flags.set(WindowFlags::NO_TITLE_BAR, no_titlebar);
            }
            if ui.checkbox("No Resize", &mut no_resize) {
                self.window_flags.set(WindowFlags::NO_RESIZE, no_resize);
            }
            if ui.checkbox("No Move", &mut no_move) {
                self.window_flags.set(WindowFlags::NO_MOVE, no_move);
            }
        }
    }
    
    /// Demo 1: Basic shape drawing with ImGui draw list
    fn render_basic_shapes_demo(&self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Basic Shapes Demo")
            .size([400.0, 300.0], Condition::FirstUseEver)
            .position([320.0, 10.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("Basic Shape Drawing Examples");
            ui.separator();
            
            let draw_list = ui.get_window_draw_list();
            let cursor_pos = ui.cursor_screen_pos();
            
            // Rectangle examples
            ui.text("Rectangles:");
            
            // Filled rectangle
            draw_list
                .add_rect_filled(
                    [cursor_pos[0], cursor_pos[1] + 20.0],
                    [cursor_pos[0] + 100.0, cursor_pos[1] + 60.0],
                    [1.0, 0.0, 0.0, 0.5], // Semi-transparent red
                )
                .build();
            
            // Outlined rectangle
            draw_list
                .add_rect(
                    [cursor_pos[0] + 110.0, cursor_pos[1] + 20.0],
                    [cursor_pos[0] + 210.0, cursor_pos[1] + 60.0],
                    [0.0, 1.0, 0.0, 1.0], // Green outline
                )
                .thickness(2.0)
                .build();
            
            ui.dummy([0.0, 70.0]); // Space for rectangles
            
            // Circle examples
            ui.text("Circles:");
            let circle_center = [cursor_pos[0] + 50.0, ui.cursor_screen_pos()[1] + 40.0];
            
            // Filled circle
            draw_list
                .add_circle_filled(
                    circle_center,
                    30.0, // radius
                    [0.0, 0.0, 1.0, 0.7], // Blue
                )
                .num_segments(32)
                .build();
            
            // Outlined circle
            draw_list
                .add_circle(
                    [circle_center[0] + 100.0, circle_center[1]],
                    25.0,
                    [1.0, 1.0, 0.0, 1.0], // Yellow
                )
                .thickness(3.0)
                .num_segments(16)
                .build();
            
            ui.dummy([0.0, 80.0]); // Space for circles
            
            // Line examples
            ui.text("Lines:");
            let line_start = ui.cursor_screen_pos();
            
            for i in 0..5 {
                let y_offset = i as f32 * 8.0;
                let thickness = (i + 1) as f32;
                let alpha = 1.0 - (i as f32 * 0.15);
                
                draw_list
                    .add_line(
                        [line_start[0], line_start[1] + y_offset],
                        [line_start[0] + 200.0, line_start[1] + y_offset],
                        [1.0, 0.5, 0.0, alpha], // Orange with varying alpha
                    )
                    .thickness(thickness)
                    .build();
            }
        }
    }
    
    /// Demo 2: Advanced text rendering techniques
    fn render_text_rendering_demo(&self, ui: &Ui, unicode_text: &UnicodeTextRenderer) {
        if let Some(_window) = ui
            .window("Text Rendering Demo")
            .size([400.0, 350.0], Condition::FirstUseEver)
            .position([730.0, 10.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("Text Rendering Examples");
            ui.separator();
            
            // Basic colored text
            ui.text_colored([1.0, 0.0, 0.0, 1.0], "Red text");
            ui.text_colored([0.0, 1.0, 0.0, 1.0], "Green text");
            ui.text_colored([0.0, 0.0, 1.0, 1.0], "Blue text");
            
            ui.separator();
            
            // Text with background using draw list
            let draw_list = ui.get_window_draw_list();
            let text_pos = ui.cursor_screen_pos();
            let text = "Text with background";
            let text_size = ui.calc_text_size(text);
            let padding = [4.0, 2.0];
            
            // Background
            draw_list
                .add_rect_filled(
                    [text_pos[0] - padding[0], text_pos[1] - padding[1]],
                    [text_pos[0] + text_size[0] + padding[0], text_pos[1] + text_size[1] + padding[1]],
                    [0.2, 0.2, 0.2, 0.8], // Dark background
                )
                .build();
            
            // Text
            draw_list.add_text(text_pos, [1.0, 1.0, 1.0, 1.0], text);
            
            ui.dummy([0.0, text_size[1] + padding[1] * 2.0]);
            
            // Text with shadow effect
            let shadow_text = "Text with shadow";
            let shadow_pos = ui.cursor_screen_pos();
            
            // Shadow (offset by 1 pixel)
            draw_list.add_text(
                [shadow_pos[0] + 1.0, shadow_pos[1] + 1.0],
                [0.0, 0.0, 0.0, 0.5], // Semi-transparent black
                shadow_text,
            );
            
            // Main text
            draw_list.add_text(shadow_pos, [1.0, 1.0, 1.0, 1.0], shadow_text);
            
            ui.dummy([0.0, 20.0]);
            
            // Outlined text effect
            let outline_text = "Outlined text";
            let outline_pos = ui.cursor_screen_pos();
            
            // Draw outline by rendering text in 8 directions
            let offsets = [
                [-1.0, -1.0], [0.0, -1.0], [1.0, -1.0],
                [-1.0,  0.0],              [1.0,  0.0],
                [-1.0,  1.0], [0.0,  1.0], [1.0,  1.0],
            ];
            
            for offset in &offsets {
                draw_list.add_text(
                    [outline_pos[0] + offset[0], outline_pos[1] + offset[1]],
                    [0.0, 0.0, 0.0, 1.0], // Black outline
                    outline_text,
                );
            }
            
            // Main text
            draw_list.add_text(outline_pos, [1.0, 1.0, 0.0, 1.0], outline_text);
            
            ui.dummy([0.0, 20.0]);
            
            // Gradient text effect (using multiple text draws)
            let gradient_text = "Gradient effect";
            let gradient_pos = ui.cursor_screen_pos();
            let char_width = ui.calc_text_size("A")[0];
            
            for (i, ch) in gradient_text.chars().enumerate() {
                let t = i as f32 / gradient_text.len() as f32;
                let color = [
                    1.0 - t,     // Red to black
                    t,           // Black to green
                    0.5,         // Constant blue
                    1.0,
                ];
                
                draw_list.add_text(
                    [gradient_pos[0] + i as f32 * char_width, gradient_pos[1]],
                    color,
                    &ch.to_string(),
                );
            }
        }
    }
    
    /// Demo 3: Advanced graphics and custom drawing
    fn render_advanced_graphics_demo(&self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Advanced Graphics Demo")
            .size([400.0, 400.0], Condition::FirstUseEver)
            .position([320.0, 320.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("Advanced Graphics Examples");
            ui.separator();
            
            let draw_list = ui.get_window_draw_list();
            let start_pos = ui.cursor_screen_pos();
            
            // Polygon drawing
            ui.text("Custom Polygon:");
            let polygon_center = [start_pos[0] + 100.0, start_pos[1] + 80.0];
            let polygon_radius = 40.0;
            let polygon_sides = 6;
            
            let mut polygon_points = Vec::new();
            for i in 0..polygon_sides {
                let angle = (i as f32 / polygon_sides as f32) * 2.0 * std::f32::consts::PI;
                polygon_points.push([
                    polygon_center[0] + polygon_radius * angle.cos(),
                    polygon_center[1] + polygon_radius * angle.sin(),
                ]);
            }
            
            draw_list
                .add_convex_poly_filled(&polygon_points, [0.5, 0.0, 0.5, 0.7])
                .build();
            
            ui.dummy([0.0, 120.0]);
            
            // Bezier curve
            ui.text("Bezier Curve:");
            let curve_start = ui.cursor_screen_pos();
            
            draw_list
                .add_bezier_cubic(
                    [curve_start[0], curve_start[1] + 20.0],     // Start point
                    [curve_start[0] + 50.0, curve_start[1]],    // Control point 1
                    [curve_start[0] + 150.0, curve_start[1] + 40.0], // Control point 2
                    [curve_start[0] + 200.0, curve_start[1] + 20.0], // End point
                    [0.0, 1.0, 1.0, 1.0], // Cyan
                )
                .thickness(3.0)
                .build();
            
            ui.dummy([0.0, 60.0]);
            
            // Grid pattern
            ui.text("Grid Pattern:");
            let grid_start = ui.cursor_screen_pos();
            let grid_size = 150.0;
            let grid_step = 15.0;
            
            // Horizontal lines
            let mut y = grid_start[1];
            while y <= grid_start[1] + grid_size {
                draw_list
                    .add_line(
                        [grid_start[0], y],
                        [grid_start[0] + grid_size, y],
                        [0.5, 0.5, 0.5, 0.3],
                    )
                    .thickness(1.0)
                    .build();
                y += grid_step;
            }
            
            // Vertical lines
            let mut x = grid_start[0];
            while x <= grid_start[0] + grid_size {
                draw_list
                    .add_line(
                        [x, grid_start[1]],
                        [x, grid_start[1] + grid_size],
                        [0.5, 0.5, 0.5, 0.3],
                    )
                    .thickness(1.0)
                    .build();
                x += grid_step;
            }
            
            // Highlight center
            draw_list
                .add_circle_filled(
                    [grid_start[0] + grid_size / 2.0, grid_start[1] + grid_size / 2.0],
                    5.0,
                    [1.0, 0.0, 0.0, 1.0],
                )
                .build();
        }
    }
    
    /// Demo 4: Animated elements
    fn render_animations_demo(&mut self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Animations Demo")
            .size([400.0, 300.0], Condition::FirstUseEver)
            .position([730.0, 370.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("Animation Examples");
            ui.separator();
            
            let time = self.animation_timer.elapsed().as_secs_f32();
            let draw_list = ui.get_window_draw_list();
            let start_pos = ui.cursor_screen_pos();
            
            // Rotating circle
            ui.text("Rotating Circle:");
            let rotation_center = [start_pos[0] + 100.0, start_pos[1] + 50.0];
            let rotation_radius = 30.0;
            let orbit_radius = 40.0;
            
            let orbit_x = rotation_center[0] + orbit_radius * (time * 2.0).cos();
            let orbit_y = rotation_center[1] + orbit_radius * (time * 2.0).sin();
            
            // Orbit path
            draw_list
                .add_circle(
                    rotation_center,
                    orbit_radius,
                    [0.3, 0.3, 0.3, 0.5],
                )
                .thickness(1.0)
                .build();
            
            // Moving circle
            draw_list
                .add_circle_filled(
                    [orbit_x, orbit_y],
                    8.0,
                    [1.0, 0.5, 0.0, 1.0], // Orange
                )
                .build();
            
            ui.dummy([0.0, 120.0]);
            
            // Pulsing rectangle
            ui.text("Pulsing Rectangle:");
            let pulse_pos = ui.cursor_screen_pos();
            let pulse_scale = 1.0 + 0.3 * (time * 4.0).sin();
            let pulse_size = [50.0 * pulse_scale, 30.0 * pulse_scale];
            let pulse_alpha = 0.5 + 0.3 * (time * 3.0).sin();
            
            draw_list
                .add_rect_filled(
                    [pulse_pos[0], pulse_pos[1]],
                    [pulse_pos[0] + pulse_size[0], pulse_pos[1] + pulse_size[1]],
                    [0.0, 1.0, 0.0, pulse_alpha],
                )
                .build();
            
            ui.dummy([0.0, 60.0]);
            
            // Color cycling text
            ui.text("Color Cycling:");
            let cycle_pos = ui.cursor_screen_pos();
            let hue = (time * 0.5) % 1.0;
            let color = Self::hsv_to_rgb(hue, 1.0, 1.0);
            
            draw_list.add_text(
                cycle_pos,
                [color.0, color.1, color.2, 1.0],
                "Cycling Colors!",
            );
        }
    }
    
    /// Demo 5: Interactive elements
    fn render_interactive_demo(&mut self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Interactive Demo")
            .size([400.0, 350.0], Condition::FirstUseEver)
            .position([1140.0, 10.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("Interactive Elements");
            ui.separator();
            
            // Sliders affecting drawing
            ui.slider_float("Demo Float", &mut self.demo_float, 0.0, 1.0);
            ui.color_edit4_config("Demo Color", &mut self.demo_color)
                .flags(ColorEditFlags::NO_ALPHA)
                .build();
            ui.slider_float2("Position", &mut self.demo_position, 0.0, 200.0);
            ui.slider_float("Alpha", &mut self.demo_alpha, 0.0, 1.0);
            
            ui.separator();
            
            // Interactive drawing area
            let draw_list = ui.get_window_draw_list();
            let draw_start = ui.cursor_screen_pos();
            
            // Background for drawing area
            draw_list
                .add_rect_filled(
                    draw_start,
                    [draw_start[0] + 300.0, draw_start[1] + 150.0],
                    [0.1, 0.1, 0.1, 1.0],
                )
                .build();
            
            // Interactive rectangle controlled by sliders
            let rect_size = [50.0 * self.demo_float + 20.0, 30.0 * self.demo_float + 20.0];
            let mut color = self.demo_color;
            color[3] = self.demo_alpha; // Apply alpha
            
            draw_list
                .add_rect_filled(
                    [draw_start[0] + self.demo_position[0], draw_start[1] + self.demo_position[1]],
                    [draw_start[0] + self.demo_position[0] + rect_size[0], 
                     draw_start[1] + self.demo_position[1] + rect_size[1]],
                    color,
                )
                .build();
            
            // Show coordinates
            ui.dummy([0.0, 160.0]);
            ui.text(&format!("Rectangle size: {:.1} x {:.1}", rect_size[0], rect_size[1]));
            ui.text(&format!("Position: {:.1}, {:.1}", self.demo_position[0], self.demo_position[1]));
            ui.text(&format!("Color: R={:.2} G={:.2} B={:.2} A={:.2}", 
                           color[0], color[1], color[2], color[3]));
        }
    }
    
    /// Demo 6: Performance-optimized rendering
    fn render_performance_demo(&self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Performance Demo")
            .size([400.0, 400.0], Condition::FirstUseEver)
            .position([1140.0, 370.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("Performance Optimization Examples");
            ui.separator();
            
            // Demonstrate efficient batch drawing
            let draw_list = ui.get_window_draw_list();
            let start_pos = ui.cursor_screen_pos();
            
            ui.text("Batch Drawing (100 circles):");
            
            // Efficient: batch all similar operations
            let start_time = Instant::now();
            
            for i in 0..100 {
                let x = start_pos[0] + (i % 10) as f32 * 25.0;
                let y = start_pos[1] + 30.0 + (i / 10) as f32 * 15.0;
                let alpha = 0.3 + 0.7 * (i as f32 / 100.0);
                
                draw_list
                    .add_circle_filled(
                        [x + 8.0, y],
                        4.0,
                        [0.0, 0.5, 1.0, alpha],
                    )
                    .build();
            }
            
            let batch_time = start_time.elapsed();
            
            ui.dummy([0.0, 170.0]);
            ui.text(&format!("Batch draw time: {:.2}μs", batch_time.as_micros()));
            
            ui.separator();
            
            // Demonstrate level-of-detail rendering
            ui.text("Level of Detail Example:");
            let lod_pos = ui.cursor_screen_pos();
            let time = self.animation_timer.elapsed().as_secs_f32();
            
            for i in 0..20 {
                let distance = i as f32 * 10.0;
                let x = lod_pos[0] + distance;
                let y = lod_pos[1] + 20.0;
                
                // Use simpler rendering for distant objects
                if distance < 100.0 {
                    // High detail: filled circle with outline
                    draw_list
                        .add_circle_filled([x, y], 6.0, [1.0, 0.0, 0.0, 0.8])
                        .build();
                    draw_list
                        .add_circle([x, y], 6.0, [1.0, 1.0, 1.0, 1.0])
                        .thickness(1.0)
                        .build();
                } else {
                    // Low detail: simple filled circle
                    draw_list
                        .add_circle_filled([x, y], 3.0, [1.0, 0.0, 0.0, 0.6])
                        .build();
                }
            }
            
            ui.dummy([0.0, 50.0]);
            
            // Show performance tips
            ui.text("Performance Tips:");
            ui.bullet_text("Batch similar draw operations");
            ui.bullet_text("Use level-of-detail for distant objects");
            ui.bullet_text("Avoid unnecessary text calculations");
            ui.bullet_text("Cache computed values when possible");
            ui.bullet_text("Use appropriate number of circle segments");
        }
    }
    
    /// Convert HSV color to RGB
    fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
        let c = v * s;
        let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
        let m = v - c;
        
        let (r, g, b) = if h < 1.0 / 6.0 {
            (c, x, 0.0)
        } else if h < 2.0 / 6.0 {
            (x, c, 0.0)
        } else if h < 3.0 / 6.0 {
            (0.0, c, x)
        } else if h < 4.0 / 6.0 {
            (0.0, x, c)
        } else if h < 5.0 / 6.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };
        
        (r + m, g + m, b + m)
    }
}

impl Default for OverlayRenderingExamples {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hsv_to_rgb_conversion() {
        let examples = OverlayRenderingExamples::new();
        
        // Test red (hue = 0)
        let (r, g, b) = OverlayRenderingExamples::hsv_to_rgb(0.0, 1.0, 1.0);
        assert!((r - 1.0).abs() < 0.01);
        assert!(g < 0.01);
        assert!(b < 0.01);
        
        // Test green (hue = 1/3)
        let (r, g, b) = OverlayRenderingExamples::hsv_to_rgb(1.0/3.0, 1.0, 1.0);
        assert!(r < 0.01);
        assert!((g - 1.0).abs() < 0.01);
        assert!(b < 0.01);
    }

    #[test]
    fn test_demo_section_enumeration() {
        let demo = OverlayRenderingExamples::new();
        assert_eq!(demo.active_demo, DemoSection::BasicShapes);
    }
}