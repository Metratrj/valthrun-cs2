/// Basic Player Counter - Complete Working Example
/// 
/// This example demonstrates a simple but complete enhancement that counts
/// and displays the number of players in the current CS2 game. It showcases:
/// 
/// - Basic enhancement structure and lifecycle
/// - Game state access through the StateRegistry
/// - Entity iteration and filtering
/// - Overlay rendering with ImGui
/// - Settings integration and persistence
/// - Input handling for toggling functionality
/// - Performance optimization with rate limiting
/// 
/// This example is ready to be copied into your controller project and serves
/// as a foundation for building more complex enhancements.

use std::time::{Duration, Instant};

use anyhow::Result;
use cs2::{StateCS2Memory, StateEntityList};
use cs2_schema_generated::cs2::client::C_CSPlayerPawn;
use imgui::Ui;
use overlay::UnicodeTextRenderer;
use utils_state::StateRegistry;

/// A complete example enhancement that demonstrates the basic patterns
/// for building CS2 tool enhancements.
pub struct BasicPlayerCounter {
    /// Whether the counter is currently enabled
    enabled: bool,
    
    /// Number of valid player entities found in the last update
    player_count: usize,
    
    /// Timestamp of the last update to implement rate limiting
    last_update: Instant,
    
    /// How often to update the player count (to avoid performance issues)
    update_interval: Duration,
    
    /// Position where the counter will be displayed on screen
    display_position: [f32; 2],
    
    /// Whether to show detailed information in the display
    show_details: bool,
    
    /// Color of the text display [R, G, B, A]
    text_color: [f32; 4],
    
    /// Background color for the counter display [R, G, B, A]  
    background_color: [f32; 4],
}

impl BasicPlayerCounter {
    /// Create a new BasicPlayerCounter with default settings
    pub fn new() -> Self {
        Self {
            enabled: true,
            player_count: 0,
            last_update: Instant::now(),
            update_interval: Duration::from_millis(500), // Update twice per second
            display_position: [10.0, 100.0],
            show_details: false,
            text_color: [1.0, 1.0, 1.0, 1.0], // White text
            background_color: [0.0, 0.0, 0.0, 0.7], // Semi-transparent black
        }
    }
    
    /// Toggle the counter on/off
    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
        log::info!("BasicPlayerCounter toggled: {}", self.enabled);
    }
    
    /// Check if enough time has passed to update the counter
    fn should_update(&self) -> bool {
        self.last_update.elapsed() >= self.update_interval
    }
    
    /// Update the player count by iterating through game entities
    fn update_player_count(&mut self, states: &StateRegistry) -> Result<()> {
        let entities = states.resolve::<StateEntityList>(())?;
        let memory = states.resolve::<StateCS2Memory>(())?;
        
        let mut count = 0;
        
        // Iterate through all entities in the game
        for entity_identity in entities.entities() {
            // Try to cast this entity to a player pawn
            if let Ok(pawn_handle) = entity_identity.handle::<dyn C_CSPlayerPawn>() {
                // Check if we can safely access the player data
                if let Some(_pawn) = pawn_handle.reference_schema(memory.view_arc()) {
                    // This is a valid player entity
                    count += 1;
                    
                    // You could access player data here if needed:
                    // let health = pawn.m_iHealth()?;
                    // let position = pawn.m_vOldOrigin()?;
                    // let team_id = pawn.m_iTeamNum()?;
                }
            }
        }
        
        self.player_count = count;
        self.last_update = Instant::now();
        
        // Log the update for debugging
        log::debug!("Updated player count: {}", self.player_count);
        
        Ok(())
    }
    
    /// Render the counter display on the overlay
    fn render_counter(&self, ui: &Ui) {
        let text = if self.show_details {
            format!("Players: {} (Updated: {:.1}s ago)", 
                   self.player_count, 
                   self.last_update.elapsed().as_secs_f32())
        } else {
            format!("Players: {}", self.player_count)
        };
        
        // Calculate text size for background
        let text_size = ui.calc_text_size(&text);
        let padding = [8.0, 4.0];
        
        // Draw background rectangle
        let draw_list = ui.get_window_draw_list();
        draw_list
            .add_rect_filled(
                self.display_position,
                [
                    self.display_position[0] + text_size[0] + padding[0] * 2.0,
                    self.display_position[1] + text_size[1] + padding[1] * 2.0,
                ],
                self.background_color,
            )
            .build();
        
        // Draw border
        draw_list
            .add_rect(
                self.display_position,
                [
                    self.display_position[0] + text_size[0] + padding[0] * 2.0,
                    self.display_position[1] + text_size[1] + padding[1] * 2.0,
                ],
                [0.5, 0.5, 0.5, 1.0], // Gray border
            )
            .thickness(1.0)
            .build();
        
        // Draw the text
        draw_list.add_text(
            [
                self.display_position[0] + padding[0],
                self.display_position[1] + padding[1],
            ],
            self.text_color,
            &text,
        );
        
        // Add a small indicator when disabled
        if !self.enabled {
            draw_list.add_text(
                [
                    self.display_position[0] + text_size[0] + padding[0] * 2.0 + 5.0,
                    self.display_position[1] + padding[1],
                ],
                [1.0, 0.0, 0.0, 1.0], // Red
                "[OFF]",
            );
        }
    }
    
    /// Render a settings window for configuration
    fn render_settings_window(&mut self, ui: &Ui) -> bool {
        let mut settings_changed = false;
        
        if ui.collapsing_header("Basic Player Counter", imgui::TreeNodeFlags::empty()) {
            ui.indent();
            
            // Enable/disable toggle
            if ui.checkbox("Enabled", &mut self.enabled) {
                settings_changed = true;
            }
            
            // Show details toggle
            if ui.checkbox("Show Details", &mut self.show_details) {
                settings_changed = true;
            }
            
            // Position sliders
            ui.text("Display Position:");
            if ui.slider_float2("##position", &mut self.display_position, 0.0, 1920.0) {
                settings_changed = true;
            }
            
            // Update interval
            let mut interval_ms = self.update_interval.as_millis() as i32;
            if ui.slider_int("Update Interval (ms)", &mut interval_ms, 100, 2000) {
                self.update_interval = Duration::from_millis(interval_ms as u64);
                settings_changed = true;
            }
            
            // Color pickers
            if ui.color_edit4("Text Color", &mut self.text_color) {
                settings_changed = true;
            }
            
            if ui.color_edit4("Background Color", &mut self.background_color) {
                settings_changed = true;
            }
            
            // Status information
            ui.separator();
            ui.text(&format!("Current Count: {}", self.player_count));
            ui.text(&format!("Last Update: {:.1}s ago", 
                           self.last_update.elapsed().as_secs_f32()));
            
            // Control buttons
            if ui.button("Force Update") {
                self.last_update = Instant::now() - self.update_interval;
                settings_changed = true;
            }
            
            ui.same_line();
            if ui.button("Reset Position") {
                self.display_position = [10.0, 100.0];
                settings_changed = true;
            }
            
            ui.unindent();
        }
        
        settings_changed
    }
}

// Note: This example doesn't implement the Enhancement trait directly because
// it's designed to be a standalone example. To use this in your application,
// you would implement the Enhancement trait like this:

/*
use controller::{Enhancement, UpdateContext, settings::AppSettings};

impl Enhancement for BasicPlayerCounter {
    fn update(&mut self, ctx: &UpdateContext) -> Result<()> {
        // Handle input for toggling (F2 key in this example)
        if ctx.input.is_key_pressed(imgui::Key::F2, false) {
            self.toggle();
        }
        
        // Update player count if needed
        if self.enabled && self.should_update() {
            self.update_player_count(&ctx.states)?;
        }
        
        Ok(())
    }
    
    fn render(
        &self,
        _states: &StateRegistry,
        ui: &Ui,
        _unicode_text: &UnicodeTextRenderer,
    ) -> Result<()> {
        if self.enabled {
            self.render_counter(ui);
        }
        Ok(())
    }
    
    fn update_settings(
        &mut self,
        ui: &Ui,
        _settings: &mut AppSettings,
    ) -> Result<bool> {
        Ok(self.render_settings_window(ui))
    }
    
    fn render_debug_window(
        &mut self,
        _states: &StateRegistry,
        ui: &Ui,
        _unicode_text: &UnicodeTextRenderer,
    ) -> Result<()> {
        if let Some(_window) = ui
            .window("Basic Player Counter Debug")
            .size([400.0, 300.0], imgui::Condition::FirstUseEver)
            .begin()
        {
            ui.text("Debug Information");
            ui.separator();
            
            ui.text(&format!("Enabled: {}", self.enabled));
            ui.text(&format!("Player Count: {}", self.player_count));
            ui.text(&format!("Update Interval: {:?}", self.update_interval));
            ui.text(&format!("Display Position: {:?}", self.display_position));
            ui.text(&format!("Show Details: {}", self.show_details));
            
            ui.separator();
            ui.text("Performance Info:");
            ui.text(&format!("Last Update: {:?}", self.last_update));
            ui.text(&format!("Time Since Update: {:.2}s", 
                           self.last_update.elapsed().as_secs_f32()));
            
            if ui.button("Force Update Now") {
                self.last_update = Instant::now() - self.update_interval;
            }
        }
        
        Ok(())
    }
}
*/

/// Example of how to integrate this with the CustomSettings system
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct BasicPlayerCounterSettings {
    pub enabled: bool,
    pub show_details: bool,
    pub display_position: [f32; 2],
    pub update_interval_ms: u64,
    pub text_color: [f32; 4],
    pub background_color: [f32; 4],
}

impl Default for BasicPlayerCounterSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            show_details: false,
            display_position: [10.0, 100.0],
            update_interval_ms: 500,
            text_color: [1.0, 1.0, 1.0, 1.0],
            background_color: [0.0, 0.0, 0.0, 0.7],
        }
    }
}

impl BasicPlayerCounterSettings {
    /// Apply these settings to a BasicPlayerCounter instance
    pub fn apply_to(&self, counter: &mut BasicPlayerCounter) {
        counter.enabled = self.enabled;
        counter.show_details = self.show_details;
        counter.display_position = self.display_position;
        counter.update_interval = Duration::from_millis(self.update_interval_ms);
        counter.text_color = self.text_color;
        counter.background_color = self.background_color;
    }
    
    /// Extract settings from a BasicPlayerCounter instance
    pub fn from_counter(&self, counter: &BasicPlayerCounter) -> Self {
        Self {
            enabled: counter.enabled,
            show_details: counter.show_details,
            display_position: counter.display_position,
            update_interval_ms: counter.update_interval.as_millis() as u64,
            text_color: counter.text_color,
            background_color: counter.background_color,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_player_counter_creation() {
        let counter = BasicPlayerCounter::new();
        assert!(counter.enabled);
        assert_eq!(counter.player_count, 0);
        assert_eq!(counter.display_position, [10.0, 100.0]);
    }

    #[test]
    fn test_toggle_functionality() {
        let mut counter = BasicPlayerCounter::new();
        assert!(counter.enabled);
        
        counter.toggle();
        assert!(!counter.enabled);
        
        counter.toggle();
        assert!(counter.enabled);
    }

    #[test]
    fn test_settings_serialization() {
        let settings = BasicPlayerCounterSettings::default();
        let serialized = serde_json::to_string(&settings).unwrap();
        let deserialized: BasicPlayerCounterSettings = serde_json::from_str(&serialized).unwrap();
        
        assert_eq!(settings.enabled, deserialized.enabled);
        assert_eq!(settings.display_position, deserialized.display_position);
    }
}