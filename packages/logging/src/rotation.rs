use crate::config::RotationConfig;
use crate::error::LogResult;
use std::fs;
use std::path::PathBuf;

pub struct LogRotation {
    config: RotationConfig,
    log_path: PathBuf,
}

impl LogRotation {
    pub fn new(config: RotationConfig, log_path: PathBuf) -> Self {
        Self { config, log_path }
    }

    pub fn check_and_rotate(&self) -> LogResult<bool> {
        if !self.config.enabled {
            return Ok(false);
        }

        if !self.log_path.exists() {
            return Ok(false);
        }

        let metadata = fs::metadata(&self.log_path)?;
        let file_size = metadata.len();

        // Check size-based rotation
        if file_size > self.config.max_size_mb * 1024 * 1024 {
            self.rotate_by_size()?;
            return Ok(true);
        }

        // Check time-based rotation
        if let Ok(modified) = metadata.modified() {
            let modified_datetime: chrono::DateTime<chrono::Utc> = chrono::DateTime::from(modified);
            let age = chrono::Utc::now()
                .signed_duration_since(modified_datetime)
                .num_days();
            if age > self.config.max_age_days as i64 {
                self.rotate_by_time()?;
                return Ok(true);
            }
        }

        Ok(false)
    }

    fn rotate_by_size(&self) -> LogResult<()> {
        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let rotated_path = self.log_path.with_extension(format!("log.{}", timestamp));
        
        fs::rename(&self.log_path, &rotated_path)?;
        self.cleanup_old_files()?;
        Ok(())
    }

    fn rotate_by_time(&self) -> LogResult<()> {
        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let rotated_path = self.log_path.with_extension(format!("log.{}", timestamp));
        
        fs::rename(&self.log_path, &rotated_path)?;
        self.cleanup_old_files()?;
        Ok(())
    }

    fn cleanup_old_files(&self) -> LogResult<()> {
        if let Some(parent) = self.log_path.parent() {
            let entries = fs::read_dir(parent)?;
            
            let mut files: Vec<_> = entries
                .filter_map(|e| e.ok())
                .filter(|e| {
                    e.path()
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .map(|ext| ext.starts_with("log."))
                        .unwrap_or(false)
                })
                .collect();

            // Sort by modification time (oldest first)
            files.sort_by(|a, b| {
                let a_time = a.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
                let b_time = b.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
                a_time.cmp(&b_time)
            });

            // Remove old files if we exceed max_files
            while files.len() > self.config.max_files as usize {
                if let Some(old_file) = files.first() {
                    fs::remove_file(old_file.path())?;
                    files.remove(0);
                }
            }
        }
        Ok(())
    }
}
