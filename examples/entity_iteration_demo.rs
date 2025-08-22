/// Entity Iteration Demo - Safe Game State Access Patterns
/// 
/// This example demonstrates how to safely iterate through CS2 game entities
/// and access their data using the schema system. It covers:
/// 
/// - Safe entity list traversal
/// - Type-safe entity casting and data access
/// - Error handling for invalid or missing entities
/// - Performance optimization for entity iteration
/// - Different entity types and their specific data
/// - Memory safety patterns and best practices
/// 
/// This serves as a comprehensive guide for reading game state in your enhancements.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use anyhow::Result;
use cs2::{StateCS2Memory, StateEntityList, StateLocalPlayerController};
use cs2_schema_generated::cs2::client::{C_CSPlayerPawn, C_CSPlayerController, C_PlantedC4, C_BaseEntity};
use imgui::{Ui, Condition};
use overlay::UnicodeTextRenderer;
use utils_state::StateRegistry;

/// Comprehensive demonstration of entity iteration and data access
pub struct EntityIterationDemo {
    /// Whether the demo is enabled
    enabled: bool,
    
    /// Timestamp of last entity scan
    last_update: Instant,
    
    /// How often to update entity information
    update_interval: Duration,
    
    /// Collected entity statistics
    entity_stats: EntityStats,
    
    /// Detailed information about discovered entities
    entity_details: Vec<EntityInfo>,
    
    /// Current display mode
    display_mode: DisplayMode,
    
    /// Maximum number of entities to display in detailed view
    max_display_entities: usize,
}

#[derive(Debug, Clone)]
struct EntityStats {
    total_entities: usize,
    player_pawns: usize,
    player_controllers: usize,
    planted_bombs: usize,
    other_entities: usize,
    valid_entities: usize,
    invalid_entities: usize,
}

#[derive(Debug, Clone)]
struct EntityInfo {
    entity_index: usize,
    entity_type: String,
    class_name: String,
    is_valid: bool,
    position: Option<[f32; 3]>,
    health: Option<i32>,
    team_id: Option<u8>,
    additional_info: HashMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum DisplayMode {
    Statistics,
    DetailedList,
    PlayerFocus,
    EntityTypes,
}

impl EntityIterationDemo {
    pub fn new() -> Self {
        Self {
            enabled: true,
            last_update: Instant::now(),
            update_interval: Duration::from_millis(1000), // Update every second
            entity_stats: EntityStats::new(),
            entity_details: Vec::new(),
            display_mode: DisplayMode::Statistics,
            max_display_entities: 20,
        }
    }
    
    /// Main update function - scans all entities and collects information
    pub fn update(&mut self, states: &StateRegistry) -> Result<()> {
        if !self.enabled || !self.should_update() {
            return Ok(());
        }
        
        self.scan_all_entities(states)?;
        self.last_update = Instant::now();
        
        Ok(())
    }
    
    /// Main rendering function
    pub fn render(&mut self, ui: &Ui, _states: &StateRegistry, _unicode_text: &UnicodeTextRenderer) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }
        
        self.render_control_window(ui);
        
        match self.display_mode {
            DisplayMode::Statistics => self.render_statistics_window(ui),
            DisplayMode::DetailedList => self.render_detailed_list_window(ui),
            DisplayMode::PlayerFocus => self.render_player_focus_window(ui),
            DisplayMode::EntityTypes => self.render_entity_types_window(ui),
        }
        
        Ok(())
    }
    
    /// Check if enough time has passed for an update
    fn should_update(&self) -> bool {
        self.last_update.elapsed() >= self.update_interval
    }
    
    /// Comprehensive entity scanning function
    fn scan_all_entities(&mut self, states: &StateRegistry) -> Result<()> {
        // Clear previous data
        self.entity_stats = EntityStats::new();
        self.entity_details.clear();
        
        // Get required state objects
        let entities = states.resolve::<StateEntityList>(())?;
        let memory = states.resolve::<StateCS2Memory>(())?;
        
        log::debug!("Starting entity scan...");
        
        // Iterate through all entities
        for (index, entity_identity) in entities.entities().enumerate() {
            self.entity_stats.total_entities += 1;
            
            // Create basic entity info
            let mut entity_info = EntityInfo {
                entity_index: index,
                entity_type: "Unknown".to_string(),
                class_name: "Unknown".to_string(),
                is_valid: false,
                position: None,
                health: None,
                team_id: None,
                additional_info: HashMap::new(),
            };
            
            // Try to access the entity as different types
            self.try_access_as_player_pawn(&mut entity_info, entity_identity, memory.view_arc())?;
            self.try_access_as_player_controller(&mut entity_info, entity_identity, memory.view_arc())?;
            self.try_access_as_planted_bomb(&mut entity_info, entity_identity, memory.view_arc())?;
            self.try_access_as_base_entity(&mut entity_info, entity_identity, memory.view_arc())?;
            
            // Update statistics
            if entity_info.is_valid {
                self.entity_stats.valid_entities += 1;
            } else {
                self.entity_stats.invalid_entities += 1;
            }
            
            // Store detailed information (limited to prevent memory issues)
            if self.entity_details.len() < self.max_display_entities * 2 {
                self.entity_details.push(entity_info);
            }
        }
        
        log::debug!("Entity scan complete. Found {} total entities, {} valid", 
                   self.entity_stats.total_entities, self.entity_stats.valid_entities);
        
        Ok(())
    }
    
    /// Try to access entity as a player pawn
    fn try_access_as_player_pawn(
        &mut self,
        entity_info: &mut EntityInfo,
        entity_identity: &cs2::EntityIdentity,
        memory_view: std::sync::Arc<cs2::MemoryView>,
    ) -> Result<()> {
        if let Ok(pawn_handle) = entity_identity.handle::<dyn C_CSPlayerPawn>() {
            if let Some(pawn) = pawn_handle.reference_schema(memory_view) {
                entity_info.entity_type = "PlayerPawn".to_string();
                entity_info.is_valid = true;
                self.entity_stats.player_pawns += 1;
                
                // Extract player pawn specific data
                if let Ok(health) = pawn.m_iHealth() {
                    entity_info.health = Some(health);
                }
                
                if let Ok(team_num) = pawn.m_iTeamNum() {
                    entity_info.team_id = Some(team_num);
                }
                
                if let Ok(origin) = pawn.m_vOldOrigin() {
                    entity_info.position = Some([origin.x, origin.y, origin.z]);
                }
                
                // Additional player pawn information
                if let Ok(armor) = pawn.m_ArmorValue() {
                    entity_info.additional_info.insert("armor".to_string(), armor.to_string());
                }
                
                if let Ok(has_helmet) = pawn.m_bHasHelmet() {
                    entity_info.additional_info.insert("has_helmet".to_string(), has_helmet.to_string());
                }
                
                if let Ok(velocity) = pawn.m_vecVelocity() {
                    let speed = (velocity.x.powi(2) + velocity.y.powi(2) + velocity.z.powi(2)).sqrt();
                    entity_info.additional_info.insert("speed".to_string(), format!("{:.1}", speed));
                }
                
                // Try to get class name
                entity_info.class_name = "C_CSPlayerPawn".to_string();
            }
        }
        
        Ok(())
    }
    
    /// Try to access entity as a player controller
    fn try_access_as_player_controller(
        &mut self,
        entity_info: &mut EntityInfo,
        entity_identity: &cs2::EntityIdentity,
        memory_view: std::sync::Arc<cs2::MemoryView>,
    ) -> Result<()> {
        if let Ok(controller_handle) = entity_identity.handle::<dyn C_CSPlayerController>() {
            if let Some(controller) = controller_handle.reference_schema(memory_view) {
                if !entity_info.is_valid {
                    entity_info.entity_type = "PlayerController".to_string();
                    entity_info.is_valid = true;
                    self.entity_stats.player_controllers += 1;
                    entity_info.class_name = "C_CSPlayerController".to_string();
                    
                    // Extract controller specific data
                    if let Ok(connected) = controller.m_bConnected() {
                        entity_info.additional_info.insert("connected".to_string(), connected.to_string());
                    }
                    
                    if let Ok(team_num) = controller.m_iTeamNum() {
                        entity_info.team_id = Some(team_num);
                    }
                    
                    // Try to get player name (if available)
                    // Note: Player names might not always be available depending on the schema
                    entity_info.additional_info.insert("type".to_string(), "controller".to_string());
                }
            }
        }
        
        Ok(())
    }
    
    /// Try to access entity as a planted bomb
    fn try_access_as_planted_bomb(
        &mut self,
        entity_info: &mut EntityInfo,
        entity_identity: &cs2::EntityIdentity,
        memory_view: std::sync::Arc<cs2::MemoryView>,
    ) -> Result<()> {
        if let Ok(bomb_handle) = entity_identity.handle::<dyn C_PlantedC4>() {
            if let Some(bomb) = bomb_handle.reference_schema(memory_view) {
                entity_info.entity_type = "PlantedBomb".to_string();
                entity_info.is_valid = true;
                self.entity_stats.planted_bombs += 1;
                entity_info.class_name = "C_PlantedC4".to_string();
                
                // Extract bomb specific data
                if let Ok(origin) = bomb.m_vecOrigin() {
                    entity_info.position = Some([origin.x, origin.y, origin.z]);
                }
                
                if let Ok(bomb_defused) = bomb.m_bBombDefused() {
                    entity_info.additional_info.insert("defused".to_string(), bomb_defused.to_string());
                }
                
                if let Ok(timer_length) = bomb.m_flTimerLength() {
                    entity_info.additional_info.insert("timer_length".to_string(), format!("{:.1}s", timer_length));
                }
                
                if let Ok(defuse_length) = bomb.m_flDefuseLength() {
                    entity_info.additional_info.insert("defuse_length".to_string(), format!("{:.1}s", defuse_length));
                }
            }
        }
        
        Ok(())
    }
    
    /// Try to access entity as a base entity (fallback)
    fn try_access_as_base_entity(
        &mut self,
        entity_info: &mut EntityInfo,
        entity_identity: &cs2::EntityIdentity,
        memory_view: std::sync::Arc<cs2::MemoryView>,
    ) -> Result<()> {
        if !entity_info.is_valid {
            if let Ok(base_handle) = entity_identity.handle::<dyn C_BaseEntity>() {
                if let Some(base_entity) = base_handle.reference_schema(memory_view) {
                    entity_info.entity_type = "BaseEntity".to_string();
                    entity_info.is_valid = true;
                    self.entity_stats.other_entities += 1;
                    entity_info.class_name = "C_BaseEntity".to_string();
                    
                    // Extract basic entity data
                    if let Ok(origin) = base_entity.m_vecOrigin() {
                        entity_info.position = Some([origin.x, origin.y, origin.z]);
                    }
                    
                    if let Ok(team_num) = base_entity.m_iTeamNum() {
                        entity_info.team_id = Some(team_num);
                    }
                    
                    entity_info.additional_info.insert("type".to_string(), "base_entity".to_string());
                }
            }
        }
        
        Ok(())
    }
    
    /// Render the main control window
    fn render_control_window(&mut self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Entity Iteration Demo")
            .size([300.0, 200.0], Condition::FirstUseEver)
            .position([10.0, 10.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("🔍 Entity Analysis Tool");
            ui.separator();
            
            // Display mode selection
            ui.text("Display Mode:");
            if ui.radio_button("Statistics", self.display_mode == DisplayMode::Statistics) {
                self.display_mode = DisplayMode::Statistics;
            }
            if ui.radio_button("Detailed List", self.display_mode == DisplayMode::DetailedList) {
                self.display_mode = DisplayMode::DetailedList;
            }
            if ui.radio_button("Player Focus", self.display_mode == DisplayMode::PlayerFocus) {
                self.display_mode = DisplayMode::PlayerFocus;
            }
            if ui.radio_button("Entity Types", self.display_mode == DisplayMode::EntityTypes) {
                self.display_mode = DisplayMode::EntityTypes;
            }
            
            ui.separator();
            
            // Control options
            ui.checkbox("Enabled", &mut self.enabled);
            
            let mut interval_ms = self.update_interval.as_millis() as i32;
            if ui.slider_int("Update Interval (ms)", &mut interval_ms, 500, 5000) {
                self.update_interval = Duration::from_millis(interval_ms as u64);
            }
            
            ui.slider_int("Max Display", &mut self.max_display_entities, 5, 50);
            
            // Quick stats
            ui.separator();
            ui.text(&format!("Last Update: {:.1}s ago", self.last_update.elapsed().as_secs_f32()));
            ui.text(&format!("Total Entities: {}", self.entity_stats.total_entities));
        }
    }
    
    /// Render statistics window
    fn render_statistics_window(&self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Entity Statistics")
            .size([350.0, 300.0], Condition::FirstUseEver)
            .position([320.0, 10.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("📊 Entity Statistics");
            ui.separator();
            
            ui.text(&format!("Total Entities: {}", self.entity_stats.total_entities));
            ui.text(&format!("Valid Entities: {}", self.entity_stats.valid_entities));
            ui.text(&format!("Invalid Entities: {}", self.entity_stats.invalid_entities));
            
            ui.separator();
            ui.text("Entity Types:");
            ui.bullet_text(&format!("Player Pawns: {}", self.entity_stats.player_pawns));
            ui.bullet_text(&format!("Player Controllers: {}", self.entity_stats.player_controllers));
            ui.bullet_text(&format!("Planted Bombs: {}", self.entity_stats.planted_bombs));
            ui.bullet_text(&format!("Other Entities: {}", self.entity_stats.other_entities));
            
            ui.separator();
            
            // Validity percentage
            let valid_percentage = if self.entity_stats.total_entities > 0 {
                (self.entity_stats.valid_entities as f32 / self.entity_stats.total_entities as f32) * 100.0
            } else {
                0.0
            };
            
            ui.text(&format!("Validity Rate: {:.1}%", valid_percentage));
            
            // Progress bar for validity
            ui.progress_bar(valid_percentage / 100.0)
                .size([200.0, 0.0])
                .overlay_text(&format!("{:.1}%", valid_percentage))
                .build();
            
            ui.separator();
            ui.text("Performance Info:");
            ui.text(&format!("Update Interval: {:?}", self.update_interval));
            ui.text(&format!("Entities Cached: {}", self.entity_details.len()));
        }
    }
    
    /// Render detailed entity list
    fn render_detailed_list_window(&self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Detailed Entity List")
            .size([600.0, 400.0], Condition::FirstUseEver)
            .position([680.0, 10.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("📋 Detailed Entity Information");
            ui.separator();
            
            if ui.begin_table_with_flags("entities", 5, imgui::TableFlags::BORDERS | imgui::TableFlags::RESIZABLE) {
                ui.table_setup_column("Index");
                ui.table_setup_column("Type");
                ui.table_setup_column("Class");
                ui.table_setup_column("Position");
                ui.table_setup_column("Details");
                ui.table_headers_row();
                
                for (idx, entity) in self.entity_details.iter().take(self.max_display_entities).enumerate() {
                    ui.table_next_row();
                    
                    ui.table_set_column_index(0);
                    ui.text(&entity.entity_index.to_string());
                    
                    ui.table_set_column_index(1);
                    if entity.is_valid {
                        ui.text_colored([0.0, 1.0, 0.0, 1.0], &entity.entity_type);
                    } else {
                        ui.text_colored([1.0, 0.0, 0.0, 1.0], &entity.entity_type);
                    }
                    
                    ui.table_set_column_index(2);
                    ui.text(&entity.class_name);
                    
                    ui.table_set_column_index(3);
                    if let Some(pos) = entity.position {
                        ui.text(&format!("{:.0}, {:.0}, {:.0}", pos[0], pos[1], pos[2]));
                    } else {
                        ui.text("N/A");
                    }
                    
                    ui.table_set_column_index(4);
                    let mut details = Vec::new();
                    if let Some(health) = entity.health {
                        details.push(format!("HP:{}", health));
                    }
                    if let Some(team) = entity.team_id {
                        details.push(format!("T:{}", team));
                    }
                    ui.text(&details.join(" "));
                }
                
                ui.end_table();
            }
            
            ui.separator();
            ui.text(&format!("Showing {} of {} entities", 
                           self.entity_details.len().min(self.max_display_entities), 
                           self.entity_details.len()));
        }
    }
    
    /// Render player-focused window
    fn render_player_focus_window(&self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Player Focus")
            .size([400.0, 350.0], Condition::FirstUseEver)
            .position([320.0, 320.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("👥 Player Information");
            ui.separator();
            
            let player_entities: Vec<_> = self.entity_details.iter()
                .filter(|e| e.entity_type == "PlayerPawn")
                .collect();
            
            ui.text(&format!("Found {} player pawns", player_entities.len()));
            ui.separator();
            
            for (idx, player) in player_entities.iter().enumerate() {
                if idx >= 10 { break; } // Limit display
                
                ui.text(&format!("Player {}:", idx + 1));
                ui.indent();
                
                if let Some(health) = player.health {
                    let health_color = if health > 75 {
                        [0.0, 1.0, 0.0, 1.0] // Green
                    } else if health > 25 {
                        [1.0, 1.0, 0.0, 1.0] // Yellow
                    } else {
                        [1.0, 0.0, 0.0, 1.0] // Red
                    };
                    ui.text_colored(health_color, &format!("Health: {}", health));
                }
                
                if let Some(team) = player.team_id {
                    let team_name = match team {
                        2 => "Terrorist",
                        3 => "Counter-Terrorist",
                        _ => "Spectator",
                    };
                    ui.text(&format!("Team: {} ({})", team_name, team));
                }
                
                if let Some(pos) = player.position {
                    ui.text(&format!("Position: ({:.0}, {:.0}, {:.0})", pos[0], pos[1], pos[2]));
                }
                
                // Additional info
                for (key, value) in &player.additional_info {
                    ui.text(&format!("{}: {}", key, value));
                }
                
                ui.unindent();
                ui.separator();
            }
        }
    }
    
    /// Render entity types analysis
    fn render_entity_types_window(&self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Entity Types Analysis")
            .size([400.0, 300.0], Condition::FirstUseEver)
            .position([730.0, 420.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("🔬 Entity Type Analysis");
            ui.separator();
            
            // Count entities by type
            let mut type_counts: HashMap<String, usize> = HashMap::new();
            for entity in &self.entity_details {
                *type_counts.entry(entity.entity_type.clone()).or_insert(0) += 1;
            }
            
            ui.text("Entity Type Distribution:");
            for (entity_type, count) in &type_counts {
                let percentage = (*count as f32 / self.entity_details.len() as f32) * 100.0;
                ui.text(&format!("{}: {} ({:.1}%)", entity_type, count, percentage));
                
                ui.progress_bar(percentage / 100.0)
                    .size([200.0, 0.0])
                    .build();
            }
            
            ui.separator();
            
            // Class name analysis
            let mut class_counts: HashMap<String, usize> = HashMap::new();
            for entity in &self.entity_details {
                *class_counts.entry(entity.class_name.clone()).or_insert(0) += 1;
            }
            
            ui.text("Class Distribution:");
            for (class_name, count) in class_counts.iter().take(5) { // Show top 5
                ui.text(&format!("{}: {}", class_name, count));
            }
        }
    }
}

impl EntityStats {
    fn new() -> Self {
        Self {
            total_entities: 0,
            player_pawns: 0,
            player_controllers: 0,
            planted_bombs: 0,
            other_entities: 0,
            valid_entities: 0,
            invalid_entities: 0,
        }
    }
}

impl Default for EntityIterationDemo {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_stats_creation() {
        let stats = EntityStats::new();
        assert_eq!(stats.total_entities, 0);
        assert_eq!(stats.valid_entities, 0);
    }

    #[test]
    fn test_entity_info_creation() {
        let mut info = EntityInfo {
            entity_index: 0,
            entity_type: "Test".to_string(),
            class_name: "TestClass".to_string(),
            is_valid: false,
            position: None,
            health: None,
            team_id: None,
            additional_info: HashMap::new(),
        };
        
        info.additional_info.insert("test_key".to_string(), "test_value".to_string());
        assert_eq!(info.additional_info.get("test_key"), Some(&"test_value".to_string()));
    }

    #[test]
    fn test_display_mode_enumeration() {
        let demo = EntityIterationDemo::new();
        assert_eq!(demo.display_mode, DisplayMode::Statistics);
    }
}