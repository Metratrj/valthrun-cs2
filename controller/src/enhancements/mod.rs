use crate::settings::AppSettings;
use overlay::UnicodeTextRenderer;
use utils_state::StateRegistry;
use crate::UpdateContext;

/// The Enhancement trait defines the interface for all game enhancements.
/// 
/// Enhancements are modular components that can read game state, process data,
/// and render overlays. They form the core extensibility mechanism of the boilerplate.
/// 
/// # Example
/// ```rust
/// pub struct MyEnhancement {
///     enabled: bool,
/// }
/// 
/// impl Enhancement for MyEnhancement {
///     fn update(&mut self, ctx: &UpdateContext) -> anyhow::Result<()> {
///         // Read game state and process data here
///         Ok(())
///     }
///     
///     fn render(&self, states: &StateRegistry, ui: &imgui::Ui, 
///               unicode_text: &UnicodeTextRenderer) -> anyhow::Result<()> {
///         // Render overlay elements here
///         Ok(())
///     }
/// }
/// ```
pub trait Enhancement {
    /// Update the enhancement state based on current game context.
    /// 
    /// This method is called every frame and should be used to:
    /// - Read current game state from entities
    /// - Process and analyze game data  
    /// - Update internal enhancement state
    /// - Handle input for the enhancement
    fn update(&mut self, ctx: &UpdateContext) -> anyhow::Result<()>;
    
    /// Update enhancement settings through the ImGui interface.
    /// 
    /// This method is called when the settings UI is visible and allows
    /// the enhancement to render its configuration options.
    /// 
    /// # Returns
    /// Returns `Ok(true)` if settings were modified, `Ok(false)` otherwise.
    fn update_settings(
        &mut self,
        _ui: &imgui::Ui,
        _settings: &mut AppSettings,
    ) -> anyhow::Result<bool> {
        Ok(false)
    }

    /// Render the enhancement's overlay elements.
    /// 
    /// This method is called every frame during the overlay rendering phase.
    /// Use the provided ImGui context to draw overlay elements.
    fn render(
        &self,
        states: &StateRegistry,
        ui: &imgui::Ui,
        unicode_text: &UnicodeTextRenderer,
    ) -> anyhow::Result<()>;
    
    /// Render debug information in a separate debug window.
    /// 
    /// This is optional and mainly used for development and troubleshooting.
    fn render_debug_window(
        &mut self,
        _states: &StateRegistry,
        _ui: &imgui::Ui,
        _unicode_text: &UnicodeTextRenderer,
    ) -> anyhow::Result<()> {
        Ok(())
    }
}

// Example enhancement for educational purposes
mod example;
pub use example::*;

// Template enhancement for developers to copy
mod template;
pub use template::*;
