use std::{
    fs::File,
    io::{
        BufReader,
        BufWriter,
    },
    path::PathBuf,
};

use anyhow::Context;
use imgui::Key;
use serde::{
    Deserialize,
    Serialize,
};
use utils_state::{
    State,
    StateCacheType,
};

use super::HotKey;

fn bool_true() -> bool {
    true
}

fn bool_false() -> bool {
    false
}

fn default_key_settings() -> HotKey {
    Key::Pause.into()
}

/// Key toggle modes for enhancement activation
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, PartialOrd)]
pub enum KeyToggleMode {
    AlwaysOn,
    Toggle,
    Trigger,
    TriggerInverted,
    Off,
}

/// Custom settings section for your own enhancements.
/// 
/// Add your configuration fields here and implement appropriate
/// default values using serde default attributes.
/// 
/// # Example
/// ```rust
/// #[derive(Default, Deserialize, Serialize)]
/// pub struct CustomSettings {
///     #[serde(default = "bool_true")]
///     pub my_feature_enabled: bool,
///     
///     #[serde(default)]
///     pub my_float_value: f32,
/// }
/// ```
#[derive(Default, Clone, Deserialize, Serialize)]
pub struct CustomSettings {
    /// Example custom setting - remove and add your own
    #[serde(default = "bool_false")]
    pub example_custom_setting: bool,
    
    /// Example float setting with default value
    #[serde(default = "default_custom_float")]
    pub example_float_setting: f32,
}

fn default_custom_float() -> f32 {
    1.0
}

/// Simplified settings configuration for the Valthrun-CS2 boilerplate.
/// 
/// This configuration provides only the essential settings needed for the
/// boilerplate framework. Add your custom settings here as needed.
#[derive(Clone, Deserialize, Serialize)]
pub struct AppSettings {
    /// Hotkey to open the settings overlay (default: Pause key)
    #[serde(default = "default_key_settings")]
    pub key_settings: HotKey,

    /// Whether to ignore warnings about Insert key conflicts
    #[serde(default = "bool_false")]
    pub key_settings_ignore_insert_warning: bool,

    /// Whether to show the Valthrun watermark in the overlay
    #[serde(default = "bool_true")]
    pub valthrun_watermark: bool,

    /// Whether to hide overlay content from screen capture software
    #[serde(default = "bool_true")]
    pub hide_overlay_from_screen_capture: bool,

    /// Whether to render debug windows for development
    #[serde(default = "bool_false")]
    pub render_debug_window: bool,

    /// Whether to enable metrics collection
    #[serde(default = "bool_true")]
    pub metrics: bool,

    /// Example enhancement settings
    #[serde(default = "bool_true")]
    pub show_example_enhancement: bool,

    /// Template enhancement settings
    #[serde(default = "bool_false")]
    pub show_template_enhancement: bool,

    /// Custom settings section for your enhancements
    #[serde(default)]
    pub custom: CustomSettings,

    /// ImGui state serialization (managed internally)
    #[serde(default)]
    pub imgui: Option<String>,
}

impl State for AppSettings {
    type Parameter = ();

    fn cache_type() -> StateCacheType {
        StateCacheType::Persistent
    }
}

pub fn get_settings_path() -> anyhow::Result<PathBuf> {
    let exe_file = std::env::current_exe().context("missing current exe path")?;
    let base_dir = exe_file.parent().context("could not get exe directory")?;

    Ok(base_dir.join("config.yaml"))
}

pub fn load_app_settings() -> anyhow::Result<AppSettings> {
    let config_path = get_settings_path()?;
    if !config_path.is_file() {
        log::info!(
            "App config file {} does not exist.",
            config_path.to_string_lossy()
        );
        log::info!("Using default config.");
        let config: AppSettings =
            serde_yaml::from_str("").context("failed to parse empty config")?;

        return Ok(config);
    }

    let config = File::open(&config_path).with_context(|| {
        format!(
            "failed to open app config at {}",
            config_path.to_string_lossy()
        )
    })?;
    let mut config = BufReader::new(config);

    let config: AppSettings =
        serde_yaml::from_reader(&mut config).context("failed to parse app config")?;

    log::info!("Loaded app config from {}", config_path.to_string_lossy());
    Ok(config)
}

pub fn save_app_settings(settings: &AppSettings) -> anyhow::Result<()> {
    let config_path = get_settings_path()?;
    let config = File::options()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&config_path)
        .with_context(|| {
            format!(
                "failed to open app config at {}",
                config_path.to_string_lossy()
            )
        })?;
    let mut config = BufWriter::new(config);

    serde_yaml::to_writer(&mut config, settings).context("failed to serialize config")?;

    log::debug!("Saved app config.");
    Ok(())
}
