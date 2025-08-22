/// Example Enhancement - Educational Demonstration
/// 
/// This enhancement demonstrates basic usage of the enhancement framework,
/// including game state reading, overlay rendering, and settings management.
/// 
/// Use this as a reference when creating your own enhancements.

use std::time::{Duration, Instant};

use cs2::{StateCS2Memory, StateEntityList, StateLocalPlayerController};
use overlay::UnicodeTextRenderer;
use utils_state::StateRegistry;

use super::Enhancement;
use crate::{settings::AppSettings, UpdateContext};

/// Example enhancement that counts players and displays basic game information
pub struct ExampleEnhancement {
    /// Whether this enhancement is enabled
    enabled: bool,
    
    /// Current player count in the game
    player_count: usize,
    
    /// Timestamp of last update to avoid excessive processing
    last_update: Instant,
    
    /// Current frame count for demonstration
    frame_count: u64,
    
    /// Local player's team ID
    local_team_id: Option<u8>,
}

impl ExampleEnhancement {
    /// Create a new instance of the example enhancement
    pub fn new() -> Self {
        Self {
            enabled: true, // Enabled by default for demonstration
            player_count: 0,
            last_update: Instant::now(),
            frame_count: 0,
            local_team_id: None,
        }
    }
    
    /// Toggle the enhancement on/off
    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }
    
    /// Check if the enhancement is enabled
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
}

impl Enhancement for ExampleEnhancement {
    fn update(&mut self, ctx: &UpdateContext) -> anyhow::Result<()> {
        self.frame_count += 1;
        
        // Only update game state information periodically to avoid performance issues
        if self.last_update.elapsed() >= Duration::from_millis(500) {
            self.last_update = Instant::now();
            
            // Example: Access the entity list to count players
            let entities = ctx.states.resolve::<StateEntityList>(())?;
            let memory = ctx.states.resolve::<StateCS2Memory>(())?;
            
            // Count total entities for demonstration
            self.player_count = entities.entities().len();
            
            // Example: Access local player information
            if let Ok(local_player_controller) = ctx.states.resolve::<StateLocalPlayerController>(()) {
                if let Some(local_player) = local_player_controller
                    .instance
                    .value_reference(memory.view_arc()) 
                {
                    // Read local player's team ID
                    if let Ok(team_id) = local_player.m_iPendingTeamNum() {
                        self.local_team_id = Some(team_id);
                    }
                }
            }
        }
        
        // Example: Handle input (toggle with F1 key)
        if ctx.input.is_key_pressed(imgui::Key::F1, false) {
            self.toggle();
            log::info!("Example enhancement toggled: {}", self.enabled);
        }
        
        Ok(())
    }
    
    fn render(
        &self,
        _states: &StateRegistry,
        ui: &imgui::Ui,
        _unicode_text: &UnicodeTextRenderer,
    ) -> anyhow::Result<()> {
        if !self.enabled {
            return Ok(());
        }
        
        let window_pos = [10.0, 50.0];
        let window_size = [300.0, 150.0];
        
        if let Some(_window) = ui
            .window("Example Enhancement")
            .position(window_pos, imgui::Condition::FirstUseEver)
            .size(window_size, imgui::Condition::FirstUseEver)
            .always_auto_resize(true)
            .begin()
        {
            ui.text("🎮 Valthrun-CS2 Boilerplate");
            ui.separator();
            
            ui.text(&format!("Frame Count: {}", self.frame_count));
            ui.text(&format!("Entity Count: {}", self.player_count));
            
            if let Some(team_id) = self.local_team_id {
                ui.text(&format!("Local Team: {}", team_id));
            } else {
                ui.text("Local Team: Unknown");
            }
            
            ui.separator();
            ui.text_colored([0.7, 0.7, 0.7, 1.0], "Press F1 to toggle this enhancement");
        }
        
        // Example: Draw some overlay elements using ImGui draw list
        let draw_list = ui.get_window_draw_list();
        
        // Draw a simple indicator in the top-right corner
        let display_size = ui.io().display_size;
        let indicator_pos = [display_size[0] - 100.0, 10.0];
        let indicator_size = [80.0, 20.0];
        
        // Background rectangle
        draw_list
            .add_rect(
                indicator_pos,
                [indicator_pos[0] + indicator_size[0], indicator_pos[1] + indicator_size[1]],
                [0.0, 0.0, 0.0, 0.5], // Black with transparency
            )
            .filled(true)
            .build();
        
        // Status text
        let status_text = if self.enabled { "EXAMPLE ON" } else { "EXAMPLE OFF" };
        let status_color = if self.enabled {
            [0.0, 1.0, 0.0, 1.0] // Green when enabled
        } else {
            [1.0, 0.0, 0.0, 1.0] // Red when disabled
        };
        
        draw_list.add_text(
            [indicator_pos[0] + 5.0, indicator_pos[1] + 3.0],
            status_color,
            status_text,
        );
        
        Ok(())
    }
    
    fn update_settings(
        &mut self,
        ui: &imgui::Ui,
        _settings: &mut AppSettings,
    ) -> anyhow::Result<bool> {
        let mut settings_changed = false;
        
        // Example settings UI
        if ui.collapsing_header("Example Enhancement", imgui::TreeNodeFlags::empty()) {
            ui.indent();
            
            if ui.checkbox("Enabled", &mut self.enabled) {
                settings_changed = true;
            }
            
            ui.text(&format!("Current frame count: {}", self.frame_count));
            ui.text(&format!("Current entity count: {}", self.player_count));
            
            if ui.button("Reset Frame Counter") {
                self.frame_count = 0;
                settings_changed = true;
            }
            
            ui.unindent();
        }
        
        Ok(settings_changed)
    }
    
    fn render_debug_window(
        &mut self,
        _states: &StateRegistry,
        ui: &imgui::Ui,
        _unicode_text: &UnicodeTextRenderer,
    ) -> anyhow::Result<()> {
        if let Some(_window) = ui
            .window("Example Enhancement Debug")
            .size([400.0, 300.0], imgui::Condition::FirstUseEver)
            .begin()
        {
            ui.text("Debug Information for Example Enhancement");
            ui.separator();
            
            ui.text(&format!("Enabled: {}", self.enabled));
            ui.text(&format!("Frame Count: {}", self.frame_count));
            ui.text(&format!("Player Count: {}", self.player_count));
            ui.text(&format!("Last Update: {:?}", self.last_update));
            ui.text(&format!("Local Team ID: {:?}", self.local_team_id));
            
            ui.separator();
            ui.text("Available Input Keys:");
            ui.bullet_text("F1: Toggle enhancement");
            
            if ui.button("Force Update") {
                self.last_update = Instant::now() - Duration::from_secs(1);
            }
        }
        
        Ok(())
    }
}

impl Default for ExampleEnhancement {
    fn default() -> Self {
        Self::new()
    }
}