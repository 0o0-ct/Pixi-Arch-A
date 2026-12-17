use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsConfig {
    pub appearance: AppearanceSettings,
    pub hyprland: HyprlandSettings,
    pub shortcuts: ShortcutsSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceSettings {
    pub wallpaper_path: Option<String>,
    pub wallpaper_dir: Option<String>,
    pub color_scheme: String, // "auto", "light", "dark"
    pub apply_gtk_scheme: bool,
    pub auto_reload: bool,
    pub rounding: f64,
    pub blur_enabled: bool,
    pub inactive_opacity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HyprlandSettings {
    pub layout: String, // "dwindle", "master"
    pub gaps_in: f64,
    pub gaps_out: f64,
    pub border_size: f64,
    pub rounding: f64,
    pub active_opacity: f64,
    pub inactive_opacity: f64,
    pub shadows_enabled: bool,
    pub blur_enabled: bool,
    pub animations_enabled: bool,
    pub animation_style: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutsSettings {
    pub show_conflicts: bool,
    pub editor_command: String,
}

impl Default for SettingsConfig {
    fn default() -> Self {
        SettingsConfig {
            appearance: AppearanceSettings {
                wallpaper_path: None,
                wallpaper_dir: None,
                color_scheme: "auto".to_string(),
                apply_gtk_scheme: true,
                auto_reload: true,
                rounding: 12.0,
                blur_enabled: true,
                inactive_opacity: 0.95,
            },
            hyprland: HyprlandSettings {
                layout: "dwindle".to_string(),
                gaps_in: 4.0,
                gaps_out: 8.0,
                border_size: 2.0,
                rounding: 12.0,
                active_opacity: 1.0,
                inactive_opacity: 0.95,
                shadows_enabled: true,
                blur_enabled: true,
                animations_enabled: true,
                animation_style: "default".to_string(),
            },
            shortcuts: ShortcutsSettings {
                show_conflicts: true,
                editor_command: "nvim".to_string(),
            },
        }
    }
}

impl SettingsConfig {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let config_path = get_config_path();
        if config_path.exists() {
            let data = fs::read_to_string(&config_path)?;
            let config: SettingsConfig = serde_json::from_str(&data)?;
            Ok(config)
        } else {
            let config = SettingsConfig::default();
            config.save()?;
            Ok(config)
        }
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let config_path = get_config_path();
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let data = serde_json::to_string_pretty(self)?;
        fs::write(&config_path, data)?;
        Ok(())
    }
}

fn get_config_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".config")
        .join("pixi-settings")
        .join("settings.json")
}