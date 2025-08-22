use std::time::Instant;

use cs2::StateBuildInfo;
use imgui::{Condition, TreeNodeFlags};
use obfstr::obfstr;
use overlay::UnicodeTextRenderer;

use crate::Application;

/// Simplified Settings UI for the Valthrun-CS2 boilerplate.
/// 
/// This provides a clean, minimal settings interface that can be extended
/// with custom settings for your enhancements.
pub struct SettingsUI {
    discord_link_copied: Option<Instant>,
}

const VERSION: &str = env!("CARGO_PKG_VERSION");

impl SettingsUI {
    pub fn new() -> Self {
        Self {
            discord_link_copied: None,
        }
    }

    pub fn render(
        &mut self,
        app: &Application,
        ui: &imgui::Ui,
        _unicode_text: &UnicodeTextRenderer,
    ) -> bool {
        let content_font = ui.current_font().id();
        let _title_font = if let Some(font_id) = app.fonts.valthrun.font_id() {
            ui.push_font(font_id)
        } else {
            return false;
        };

        ui.window(obfstr!("Valthrun-CS2 Boilerplate"))
            .size([650.0, 400.0], Condition::FirstUseEver)
            .size_constraints([450.0, 300.0], [1200.0, 800.0])
            .title_bar(false)
            .build(|| {
                // Title with gradient colors
                {
                    for (text, color) in [
                        ("V", [0.81, 0.69, 0.06, 1.0]),
                        ("a", [0.84, 0.61, 0.15, 1.0]),
                        ("l", [0.88, 0.53, 0.23, 1.0]),
                        ("t", [0.91, 0.46, 0.32, 1.0]),
                        ("h", [0.95, 0.38, 0.40, 1.0]),
                        ("r", [0.98, 0.31, 0.49, 1.0]),
                        ("u", [1.00, 0.23, 0.57, 1.0]),
                        ("n", [1.00, 0.16, 0.66, 1.0]),
                        ("-", [0.7, 0.7, 0.7, 1.0]),
                        ("C", [0.5, 0.8, 1.0, 1.0]),
                        ("S", [0.3, 0.9, 1.0, 1.0]),
                        ("2", [0.1, 1.0, 1.0, 1.0]),
                    ] {
                        ui.text_colored(color, text);
                        ui.same_line();
                    }
                }
                ui.same_line();
                ui.text_colored([0.6, 0.6, 0.6, 1.0], " Boilerplate");
                ui.same_line();

                if ui.small_button("?") {
                    ui.open_popup("about");
                }

                ui.popup("about", || {
                    ui.text("Valthrun-CS2 Boilerplate");
                    ui.text(&format!("Version: {}", VERSION));
                    ui.separator();
                    ui.text("A starter template for CS2 external tools");
                    ui.text("Built with Rust and designed for learning");
                    ui.separator();
                    ui.text("Add your enhancements to get started!");
                });

                ui.separator();

                // Core Settings Section
                let _content_font = ui.push_font(content_font);
                if ui.collapsing_header("Core Settings", TreeNodeFlags::DEFAULT_OPEN) {
                    ui.indent();
                    
                    let settings = app.settings();

                    ui.text("Overlay Settings (Read-Only)");
                    ui.indent();
                    ui.text(&format!("Show Valthrun Watermark: {}", settings.valthrun_watermark));
                    ui.text(&format!("Hide from screen capture: {}", settings.hide_overlay_from_screen_capture));
                    ui.text(&format!("Render debug windows: {}", settings.render_debug_window));
                    ui.unindent();
                    
                    ui.dummy([0.0, 5.0]);
                    ui.text("Application Settings (Read-Only)");
                    ui.indent();
                    ui.text(&format!("Enable metrics collection: {}", settings.metrics));
                    ui.text(&format!("Settings overlay key: {:?}", settings.key_settings.0));
                    ui.text(&format!("Ignore INSERT key warning: {}", settings.key_settings_ignore_insert_warning));
                    ui.unindent();
                    ui.unindent();
                }

                // Example Enhancement Settings
                if ui.collapsing_header("Example Enhancement", TreeNodeFlags::empty()) {
                    ui.indent();
                    
                    let settings = app.settings();

                    ui.text("This section demonstrates how settings are displayed.");
                    ui.text("In a real implementation, you would add controls here.");
                    ui.separator();
                    
                    ui.text(&format!("Show Example Enhancement: {}", settings.show_example_enhancement));
                    ui.text(&format!("Show Template Enhancement: {}", settings.show_template_enhancement));
                    
                    ui.separator();
                    ui.text("Custom Settings Example:");
                    ui.text(&format!("Example Custom Setting: {}", settings.custom.example_custom_setting));
                    ui.text(&format!("Example Float Setting: {:.2}", settings.custom.example_float_setting));
                    
                    ui.unindent();
                }

                // Development Information
                if ui.collapsing_header("Development Info", TreeNodeFlags::empty()) {
                    ui.indent();
                    
                    ui.text("Add your enhancement settings sections here.");
                    ui.text("Follow the example above to create custom configurations.");
                    
                    ui.separator();
                    ui.text("System Information:");
                    
                    if let Ok(build_info) = app.app_state.resolve::<StateBuildInfo>(()) {
                        ui.text(&format!("CS2 Build: {}", build_info.revision));
                        ui.text(&format!("Build Date: {}", build_info.build_datetime));
                    }
                    
                    ui.text(&format!("Controller Version: {}", VERSION));
                    ui.text(&format!("Frame Rate: {:.1} FPS", ui.io().framerate));
                    ui.text(&format!("Memory Reads: {}", app.frame_read_calls));
                    
                    ui.unindent();
                }

                // Footer with useful links
                ui.separator();
                ui.spacing();
                
                ui.text("Getting Started:");
                ui.bullet_text("Examine the ExampleEnhancement for basic usage");
                ui.bullet_text("Copy TemplateEnhancement to create your own");
                ui.bullet_text("Add custom settings in the CustomSettings struct");
                ui.bullet_text("Implement the Enhancement trait for your features");
                
                ui.spacing();
                ui.text("Resources:");
                
                if ui.small_button("Documentation") {
                    // In a real implementation, you'd open documentation
                    // For now, just show a popup
                    ui.open_popup("docs");
                }
                
                ui.popup("docs", || {
                    ui.text("Documentation Links:");
                    ui.bullet_text("README.md - Setup instructions");
                    ui.bullet_text("docs/api/ - API documentation");
                    ui.bullet_text("examples/ - Usage examples");
                });
                
                ui.same_line();
                if ui.small_button("Discord") {
                    self.discord_link_copied = Some(Instant::now());
                    ui.set_clipboard_text("https://discord.gg/example"); // Replace with actual Discord
                }
                
                if let Some(copied_at) = self.discord_link_copied {
                    if copied_at.elapsed().as_secs() < 3 {
                        ui.same_line();
                        ui.text_colored([0.0, 1.0, 0.0, 1.0], "Link copied!");
                    } else {
                        self.discord_link_copied = None;
                    }
                }
            });
        
        false // No settings changed in read-only mode
    }
}