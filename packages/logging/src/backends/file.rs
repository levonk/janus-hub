use crate::error::LogResult;
use crate::formats::jsonc::JsoncFormatter;
use crate::logger::{Logger, LogLevel, LogEntry};
use async_trait::async_trait;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct FileBackend {
    log_level: Arc<Mutex<LogLevel>>,
    file_path: PathBuf,
}

impl FileBackend {
    pub fn new(file_path: PathBuf, log_level: LogLevel) -> LogResult<Self> {
        // Ensure parent directory exists
        if let Some(parent) = file_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        // Create file if it doesn't exist
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&file_path)?;

        Ok(Self {
            log_level: Arc::new(Mutex::new(log_level)),
            file_path,
        })
    }

    async fn write_log(&self, entry: &LogEntry) -> LogResult<()> {
        let formatted = JsoncFormatter::format(entry);
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file_path)?;
        file.write_all(formatted.as_bytes())?;
        file.flush()?;
        Ok(())
    }
}

#[async_trait]
impl Logger for FileBackend {
    async fn log(&self, entry: LogEntry) -> LogResult<()> {
        let current_level = *self.log_level.lock().await;
        if entry.level >= current_level {
            self.write_log(&entry).await?;
        }
        Ok(())
    }

    fn set_level(&mut self, level: LogLevel) {
        // Note: This is a synchronous method, but we're using Arc<Mutex>
        // In a real implementation, we'd want to handle this differently
        if let Ok(mut guard) = self.log_level.try_lock() {
            *guard = level;
        }
    }

    fn get_level(&self) -> LogLevel {
        if let Ok(guard) = self.log_level.try_lock() {
            *guard
        } else {
            LogLevel::Info // Default fallback
        }
    }
}
