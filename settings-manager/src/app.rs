use crate::backup::BackupManager;
use crate::config::SettingsConfig;
use libadwaita::prelude::*;
use libadwaita::Application;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct SettingsApp {
    pub app: Application,
    pub config: Arc<Mutex<SettingsConfig>>,
    pub backup: Arc<Mutex<BackupManager>>,
}

impl SettingsApp {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let app = Application::builder()
            .application_id("com.pixiarch.settings")
            .build();

        let config = Arc::new(Mutex::new(SettingsConfig::load()?));
        let backup = Arc::new(Mutex::new(BackupManager::new()));

        let config_clone = config.clone();
        let backup_clone = backup.clone();

        app.connect_activate(move |app| {
            crate::pages::build_ui(app, config_clone.clone(), backup_clone.clone());
        });

        Ok(SettingsApp {
            app,
            config,
            backup,
        })
    }

    pub fn run(&self) {
        self.app.run();
    }
}

pub fn get_config_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".config").join("hypr")
}