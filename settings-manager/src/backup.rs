use std::fs;
use std::path::{Path, PathBuf};
use chrono;

pub struct BackupManager {
    backup_dir: PathBuf,
}

impl BackupManager {
    pub fn new() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let backup_dir = PathBuf::from(home)
            .join(".config")
            .join("pixi-settings")
            .join("backups");

        let _ = fs::create_dir_all(&backup_dir);

        BackupManager { backup_dir }
    }

    pub fn create_backup(&mut self) -> Result<String, Box<dyn std::error::Error>> {
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
        let backup_path = self.backup_dir.join(format!("backup_{}", timestamp));
        fs::create_dir_all(&backup_path)?;

        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let config_dir = PathBuf::from(home).join(".config").join("hypr");

        if config_dir.exists() {
            let _ = copy_dir(&config_dir, &backup_path.join("hypr"));
        }

        Ok(format!("Respaldo creado en: {:?}", backup_path))
    }

    pub fn list_backups(&self) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
        let mut backups = Vec::new();
        if self.backup_dir.exists() {
            for entry in fs::read_dir(&self.backup_dir)? {
                let entry = entry?;
                if entry.file_type()?.is_dir() {
                    backups.push(entry.path());
                }
            }
        }
        backups.sort_by(|a, b| b.cmp(a));
        Ok(backups)
    }
}

fn copy_dir(src: &Path, dst: &Path) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            copy_dir(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

pub fn restore_backup(backup_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let config_dir = PathBuf::from(home).join(".config").join("hypr");

    if config_dir.exists() {
        let _ = fs::remove_dir_all(&config_dir);
    }
    fs::create_dir_all(&config_dir)?;

    if let Some(hypr_backup) = backup_path.join("hypr").to_str() {
        if Path::new(hypr_backup).exists() {
            copy_dir(Path::new(hypr_backup), &config_dir)?;
        }
    }

    Ok(())
}