/// Settings Template - Custom Settings Integration Example
/// 
/// This template demonstrates how to create custom settings structures that
/// integrate seamlessly with the Valthrun-CS2 boilerplate configuration system.
/// 
/// INSTRUCTIONS:
/// 1. Copy the relevant sections to your enhancement file or settings module
/// 2. Customize the setting names, types, and default values
/// 3. Add your settings structure to the CustomSettings in config.rs
/// 4. Implement load/save functionality in your enhancement
/// 5. Add UI controls in your enhancement's update_settings method
/// 
/// This template shows best practices for settings management, serialization,
/// validation, and integration with the application configuration system.

use serde::{Deserialize, Serialize};
use std::time::Duration;

// TODO: Replace MyFeatureSettings with your actual feature name
/// TODO: Add documentation describing what your settings control
/// 
/// Example settings structure for a custom enhancement.
/// This demonstrates various setting types and patterns you can use.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MyFeatureSettings {
    // Basic settings
    /// Whether the feature is enabled
    pub enabled: bool,
    
    /// Update frequency in milliseconds
    pub update_interval_ms: u64,
    
    // Display settings
    /// Position of the overlay element [x, y]
    pub display_position: [f32; 2],
    
    /// Scale factor for the display (0.1 to 3.0)
    pub display_scale: f32,
    
    /// Text color [R, G, B, A] (0.0 to 1.0)
    pub text_color: [f32; 4],
    
    /// Background color [R, G, B, A] (0.0 to 1.0)
    pub background_color: [f32; 4],
    
    // Behavior settings
    /// Maximum distance for detection/processing
    pub max_distance: f32,
    
    /// Sensitivity threshold (0.0 to 1.0)
    pub sensitivity: f32,
    
    /// Whether to show debug information
    pub show_debug: bool,
    
    // Advanced settings
    /// Custom hotkey configuration (key code)
    pub toggle_key: Option<u32>,
    
    /// List of custom values
    pub custom_values: Vec<f32>,
    
    /// String configuration
    pub custom_text: String,
    
    // TODO: Add your specific settings here
    // Examples of different setting types:
    // pub my_boolean_setting: bool,
    // pub my_integer_setting: i32,
    // pub my_float_setting: f32,
    // pub my_string_setting: String,
    // pub my_color_setting: [f32; 4],
    // pub my_position_setting: [f32; 2],
    // pub my_enum_setting: MyCustomEnum,
    // pub my_optional_setting: Option<SomeType>,
    // pub my_list_setting: Vec<SomeType>,
}

// TODO: If you need custom enums for settings, define them here
// Example:
// #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
// pub enum MyCustomEnum {
//     Option1,
//     Option2,
//     Option3,
// }
// 
// impl Default for MyCustomEnum {
//     fn default() -> Self {
//         Self::Option1
//     }
// }

impl Default for MyFeatureSettings {
    fn default() -> Self {
        Self {
            // TODO: Set appropriate default values for your settings
            enabled: false,
            update_interval_ms: 500,
            display_position: [10.0, 100.0],
            display_scale: 1.0,
            text_color: [1.0, 1.0, 1.0, 1.0], // White
            background_color: [0.0, 0.0, 0.0, 0.7], // Semi-transparent black
            max_distance: 1000.0,
            sensitivity: 0.5,
            show_debug: false,
            toggle_key: None,
            custom_values: vec![1.0, 2.0, 3.0],
            custom_text: "Default text".to_string(),
        }
    }
}

impl MyFeatureSettings {
    /// Create a new settings instance with default values
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Validate settings and fix any invalid values
    /// TODO: Add validation specific to your settings
    pub fn validate(&mut self) {
        // Clamp numeric values to valid ranges
        self.display_scale = self.display_scale.clamp(0.1, 3.0);
        self.sensitivity = self.sensitivity.clamp(0.0, 1.0);
        self.max_distance = self.max_distance.max(0.0);
        self.update_interval_ms = self.update_interval_ms.clamp(50, 5000);
        
        // Validate colors (ensure 0.0 to 1.0 range)
        for i in 0..4 {
            self.text_color[i] = self.text_color[i].clamp(0.0, 1.0);
            self.background_color[i] = self.background_color[i].clamp(0.0, 1.0);
        }
        
        // Validate position (keep on screen)
        self.display_position[0] = self.display_position[0].clamp(0.0, 1920.0);
        self.display_position[1] = self.display_position[1].clamp(0.0, 1080.0);
        
        // TODO: Add validation for your custom settings
        // Examples:
        // self.my_value = self.my_value.clamp(min_value, max_value);
        // if self.my_string.is_empty() {
        //     self.my_string = "default".to_string();
        // }
    }
    
    /// Convert update interval to Duration
    pub fn update_interval(&self) -> Duration {
        Duration::from_millis(self.update_interval_ms)
    }
    
    /// Set update interval from Duration
    pub fn set_update_interval(&mut self, duration: Duration) {
        self.update_interval_ms = duration.as_millis() as u64;
    }
    
    /// Check if colors are approximately equal (for UI feedback)
    pub fn colors_equal(&self, other: &Self) -> bool {
        const EPSILON: f32 = 0.001;
        
        for i in 0..4 {
            if (self.text_color[i] - other.text_color[i]).abs() > EPSILON {
                return false;
            }
            if (self.background_color[i] - other.background_color[i]).abs() > EPSILON {
                return false;
            }
        }
        
        true
    }
    
    /// TODO: Add helper methods for your settings
    /// Examples:
    // pub fn is_hotkey_set(&self) -> bool {
    //     self.toggle_key.is_some()
    // }
    // 
    // pub fn reset_to_defaults(&mut self) {
    //     *self = Self::default();
    // }
    // 
    // pub fn export_to_string(&self) -> Result<String, serde_json::Error> {
    //     serde_json::to_string_pretty(self)
    // }
    // 
    // pub fn import_from_string(&mut self, json: &str) -> Result<(), serde_json::Error> {
    //     *self = serde_json::from_str(json)?;
    //     self.validate();
    //     Ok(())
    // }
}

// TODO: Integration with CustomSettings
// Add this to your controller/src/settings/config.rs file:
/*
#[derive(Default, Deserialize, Serialize)]
pub struct CustomSettings {
    // Existing custom settings...
    
    #[serde(default)]
    pub my_feature_settings: MyFeatureSettings, // Add your settings here
    
    // TODO: Add other feature settings as needed
    // #[serde(default)]
    // pub another_feature_settings: AnotherFeatureSettings,
}
*/

// TODO: Example of how to use these settings in your enhancement
/*
impl Enhancement for MyFeature {
    fn update(&mut self, ctx: &UpdateContext) -> anyhow::Result<()> {
        // Load settings from application settings
        let app_settings = ctx.states.resolve::<AppSettings>(())?;
        let my_settings = &app_settings.custom_settings.my_feature_settings;
        
        // Apply settings to your enhancement
        self.enabled = my_settings.enabled;
        self.update_interval = my_settings.update_interval();
        self.display_position = my_settings.display_position;
        // ... apply other settings
        
        // Your enhancement logic here...
        
        Ok(())
    }
    
    fn update_settings(
        &mut self,
        ui: &imgui::Ui,
        settings: &mut AppSettings,
    ) -> anyhow::Result<bool> {
        let mut changed = false;
        let my_settings = &mut settings.custom_settings.my_feature_settings;
        
        if ui.collapsing_header("My Feature", imgui::TreeNodeFlags::empty()) {
            ui.indent();
            
            // Basic controls
            if ui.checkbox("Enabled", &mut my_settings.enabled) {
                changed = true;
            }
            
            // Numeric settings with sliders
            if ui.slider_float("Scale", &mut my_settings.display_scale, 0.1, 3.0) {
                changed = true;
            }
            
            if ui.slider_float("Sensitivity", &mut my_settings.sensitivity, 0.0, 1.0) {
                changed = true;
            }
            
            if ui.slider_float("Max Distance", &mut my_settings.max_distance, 0.0, 2000.0) {
                changed = true;
            }
            
            // Position controls
            if ui.slider_float2("Position", &mut my_settings.display_position, 0.0, 1920.0) {
                changed = true;
            }
            
            // Color pickers
            if ui.color_edit4("Text Color", &mut my_settings.text_color) {
                changed = true;
            }
            
            if ui.color_edit4("Background Color", &mut my_settings.background_color) {
                changed = true;
            }
            
            // Update interval
            let mut interval_ms = my_settings.update_interval_ms as i32;
            if ui.slider_int("Update Interval (ms)", &mut interval_ms, 50, 2000) {
                my_settings.update_interval_ms = interval_ms as u64;
                changed = true;
            }
            
            // Boolean options
            if ui.checkbox("Show Debug", &mut my_settings.show_debug) {
                changed = true;
            }
            
            // Text input
            let mut text_buffer = imgui::ImString::from(my_settings.custom_text.clone());
            if ui.input_text("Custom Text", &mut text_buffer).build() {
                my_settings.custom_text = text_buffer.to_str().to_string();
                changed = true;
            }
            
            // Buttons
            if ui.button("Reset to Defaults") {
                *my_settings = MyFeatureSettings::default();
                changed = true;
            }
            
            ui.same_line();
            if ui.button("Validate Settings") {
                my_settings.validate();
                changed = true;
            }
            
            // Status display
            ui.separator();
            ui.text("Status:");
            ui.text(&format!("Update Interval: {}ms", my_settings.update_interval_ms));
            ui.text(&format!("Custom Values: {:?}", my_settings.custom_values));
            
            ui.unindent();
        }
        
        if changed {
            my_settings.validate(); // Always validate after changes
        }
        
        Ok(changed)
    }
}
*/

// TODO: Example of advanced settings patterns

/// Example of a more complex settings structure with nested configurations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedFeatureSettings {
    /// Basic configuration
    pub basic: BasicConfig,
    
    /// Display configuration
    pub display: DisplayConfig,
    
    /// Behavior configuration
    pub behavior: BehaviorConfig,
    
    /// Performance configuration
    pub performance: PerformanceConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasicConfig {
    pub enabled: bool,
    pub name: String,
    pub version: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayConfig {
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub colors: ColorScheme,
    pub font_size: f32,
    pub transparency: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorScheme {
    pub primary: [f32; 4],
    pub secondary: [f32; 4],
    pub accent: [f32; 4],
    pub background: [f32; 4],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorConfig {
    pub auto_update: bool,
    pub update_interval_ms: u64,
    pub max_items: usize,
    pub sort_order: SortOrder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortOrder {
    Alphabetical,
    ByDistance,
    ByPriority,
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceConfig {
    pub max_fps: u32,
    pub level_of_detail: bool,
    pub background_processing: bool,
    pub cache_size: usize,
}

impl Default for AdvancedFeatureSettings {
    fn default() -> Self {
        Self {
            basic: BasicConfig {
                enabled: false,
                name: "Advanced Feature".to_string(),
                version: 1,
            },
            display: DisplayConfig {
                position: [10.0, 10.0],
                size: [300.0, 200.0],
                colors: ColorScheme {
                    primary: [1.0, 1.0, 1.0, 1.0],
                    secondary: [0.8, 0.8, 0.8, 1.0],
                    accent: [0.0, 0.5, 1.0, 1.0],
                    background: [0.0, 0.0, 0.0, 0.8],
                },
                font_size: 14.0,
                transparency: 0.9,
            },
            behavior: BehaviorConfig {
                auto_update: true,
                update_interval_ms: 100,
                max_items: 50,
                sort_order: SortOrder::ByDistance,
            },
            performance: PerformanceConfig {
                max_fps: 60,
                level_of_detail: true,
                background_processing: false,
                cache_size: 1000,
            },
        }
    }
}

impl Default for SortOrder {
    fn default() -> Self {
        Self::ByDistance
    }
}

// TODO: Unit tests for your settings
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_settings_serialization() {
        let settings = MyFeatureSettings::default();
        
        // Test serialization
        let json = serde_json::to_string(&settings).unwrap();
        assert!(!json.is_empty());
        
        // Test deserialization
        let deserialized: MyFeatureSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(settings.enabled, deserialized.enabled);
        assert_eq!(settings.update_interval_ms, deserialized.update_interval_ms);
    }

    #[test]
    fn test_settings_validation() {
        let mut settings = MyFeatureSettings::default();
        
        // Set invalid values
        settings.display_scale = 10.0; // Too high
        settings.sensitivity = -1.0; // Too low
        settings.max_distance = -100.0; // Negative
        
        // Validate should fix these
        settings.validate();
        
        assert_eq!(settings.display_scale, 3.0); // Clamped to max
        assert_eq!(settings.sensitivity, 0.0); // Clamped to min
        assert_eq!(settings.max_distance, 0.0); // Clamped to min
    }

    #[test]
    fn test_duration_conversion() {
        let settings = MyFeatureSettings::default();
        let duration = settings.update_interval();
        assert_eq!(duration, Duration::from_millis(500));
    }

    // TODO: Add tests specific to your settings
    // #[test]
    // fn test_my_custom_validation() {
    //     // Test your custom validation logic
    // }
}

/// TODO: Integration Checklist
/// 
/// To integrate custom settings into your application:
/// 
/// ✅ 1. Create your settings structure with serde derives
/// ✅ 2. Implement Default trait with sensible defaults
/// ✅ 3. Add validation methods for setting constraints
/// ✅ 4. Add your settings to CustomSettings in config.rs
/// ✅ 5. Load settings in your enhancement's update method
/// ✅ 6. Create UI controls in update_settings method
/// ✅ 7. Save settings when they change
/// ✅ 8. Add unit tests for serialization and validation
/// ✅ 9. Document your settings for other developers
/// ✅ 10. Test settings persistence across application restarts
/// 
/// Remember: Always validate settings after loading from disk or user input!