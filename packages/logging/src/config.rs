use crate::error::{LogError, LogResult};
use crate::logger::LogLevel;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashMap;
use std::path::PathBuf;
use std::str::FromStr;

fn serialize_log_level<S>(level: &LogLevel, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(&level.to_string())
}

fn deserialize_log_level<'de, D>(deserializer: D) -> Result<LogLevel, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    LogLevel::from_str(&s).map_err(serde::de::Error::custom)
}

fn serialize_log_level_map<S>(map: &HashMap<String, LogLevel>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let converted: HashMap<String, String> = map
        .iter()
        .map(|(k, v)| (k.clone(), v.to_string()))
        .collect();
    converted.serialize(serializer)
}

fn deserialize_log_level_map<'de, D>(deserializer: D) -> Result<HashMap<String, LogLevel>, D::Error>
where
    D: Deserializer<'de>,
{
    let map: HashMap<String, String> = HashMap::deserialize(deserializer)?;
    let mut result = HashMap::new();
    for (k, v) in map {
        let level = LogLevel::from_str(&v).map_err(serde::de::Error::custom)?;
        result.insert(k, level);
    }
    Ok(result)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    #[serde(serialize_with = "serialize_log_level", deserialize_with = "deserialize_log_level")]
    pub global_level: LogLevel,
    pub backends: Vec<BackendConfig>,
    pub rotation: RotationConfig,
    #[serde(serialize_with = "serialize_log_level_map", deserialize_with = "deserialize_log_level_map")]
    pub component_levels: HashMap<String, LogLevel>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendConfig {
    pub backend_type: BackendType,
    pub enabled: bool,
    pub config: serde_yaml::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackendType {
    File,
    Sqlite,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RotationConfig {
    pub enabled: bool,
    pub max_size_mb: u64,
    pub max_age_days: u64,
    pub max_files: u64,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            global_level: LogLevel::Info,
            backends: vec![BackendConfig {
                backend_type: BackendType::File,
                enabled: true,
                config: serde_yaml::from_str("path: \"logs/janus-hub.log\"").unwrap(),
            }],
            rotation: RotationConfig::default(),
            component_levels: HashMap::new(),
        }
    }
}

impl Default for RotationConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_size_mb: 100,
            max_age_days: 30,
            max_files: 10,
        }
    }
}

impl LoggingConfig {
    pub fn from_yaml(content: &str) -> LogResult<Self> {
        serde_yaml::from_str(content).map_err(|e| LogError::Config(e.to_string()))
    }

    pub fn from_file(path: &PathBuf) -> LogResult<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LogError::Config(format!("Failed to read config file: {}", e)))?;
        Self::from_yaml(&content)
    }

    pub fn to_yaml(&self) -> LogResult<String> {
        serde_yaml::to_string(self).map_err(|e| LogError::Config(e.to_string()))
    }

    pub fn get_level_for_component(&self, component: &str) -> LogLevel {
        self.component_levels
            .get(component)
            .copied()
            .unwrap_or(self.global_level)
    }
}
