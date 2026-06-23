use crate::plugin::{Plugin, PluginError, PluginHealth, PluginState};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tokio::time::interval;
use tracing::{debug, error, info, warn};

/// Health monitoring configuration
#[derive(Debug, Clone)]
pub struct HealthMonitorConfig {
    pub check_interval: Duration,
    pub failure_threshold: u32,
    pub recovery_threshold: u32,
    pub timeout: Duration,
}

impl Default for HealthMonitorConfig {
    fn default() -> Self {
        Self {
            check_interval: Duration::from_secs(30),
            failure_threshold: 3,
            recovery_threshold: 2,
            timeout: Duration::from_secs(5),
        }
    }
}

/// Plugin health status with history
#[derive(Debug, Clone)]
pub struct PluginHealthStatus {
    pub name: String,
    pub current_health: PluginHealth,
    pub state: PluginState,
    pub consecutive_failures: u32,
    pub consecutive_successes: u32,
    pub last_check: Option<Instant>,
    pub last_error: Option<String>,
}

impl PluginHealthStatus {
    pub fn new(name: String) -> Self {
        Self {
            name,
            current_health: PluginHealth::Unknown,
            state: PluginState::Unloaded,
            consecutive_failures: 0,
            consecutive_successes: 0,
            last_check: None,
            last_error: None,
        }
    }

    pub fn is_healthy(&self) -> bool {
        matches!(self.current_health, PluginHealth::Healthy)
    }

    pub fn is_degraded(&self) -> bool {
        matches!(self.current_health, PluginHealth::Degraded(_))
    }

    pub fn is_unhealthy(&self) -> bool {
        matches!(self.current_health, PluginHealth::Unhealthy(_))
    }
}

/// Health monitor for tracking plugin health over time
pub struct HealthMonitor {
    plugins: Arc<RwLock<Vec<Arc<RwLock<dyn Plugin>>>>>,
    health_status: Arc<RwLock<std::collections::HashMap<String, PluginHealthStatus>>>,
    config: HealthMonitorConfig,
    running: Arc<RwLock<bool>>,
}

impl HealthMonitor {
    pub fn new(config: HealthMonitorConfig) -> Self {
        Self {
            plugins: Arc::new(RwLock::new(Vec::new())),
            health_status: Arc::new(RwLock::new(std::collections::HashMap::new())),
            config,
            running: Arc::new(RwLock::new(false)),
        }
    }

    /// Add a plugin to monitor
    pub async fn add_plugin(&self, plugin: Arc<RwLock<dyn Plugin>>) {
        let mut plugins = self.plugins.write().await;
        let plugin_name = {
            let plugin = plugin.read().await;
            plugin.metadata().name.clone()
        };

        // Initialize health status
        let mut health_status = self.health_status.write().await;
        health_status.insert(plugin_name.clone(), PluginHealthStatus::new(plugin_name));

        plugins.push(plugin);
    }

    /// Start health monitoring
    pub async fn start(&self) -> Result<(), PluginError> {
        let mut running = self.running.write().await;
        if *running {
            return Err(PluginError::HealthCheckError("Monitor already running".to_string()));
        }
        *running = true;
        drop(running);

        info!("Starting health monitor with interval {:?}", self.config.check_interval);

        let plugins = self.plugins.clone();
        let health_status = self.health_status.clone();
        let config = self.config.clone();
        let running_flag = self.running.clone();

        tokio::spawn(async move {
            let mut interval = interval(config.check_interval);

            loop {
                interval.tick().await;

                // Check if still running
                {
                    let running = running_flag.read().await;
                    if !*running {
                        break;
                    }
                }

                // Perform health checks
                let plugins_guard = plugins.read().await;
                for plugin in plugins_guard.iter() {
                    let plugin_name = {
                        let plugin = plugin.read().await;
                        plugin.metadata().name.clone()
                    };

                    let health_result = tokio::time::timeout(
                        config.timeout,
                        {
                            let plugin = plugin.clone();
                            async move {
                                let plugin = plugin.read().await;
                                plugin.health_check().await
                            }
                        },
                    )
                    .await;

                    let health = match health_result {
                        Ok(Ok(h)) => h,
                        Ok(Err(e)) => {
                            error!("Health check failed for {}: {}", plugin_name, e);
                            PluginHealth::Unhealthy(e.to_string())
                        }
                        Err(_) => {
                            warn!("Health check timeout for {}", plugin_name);
                            PluginHealth::Unhealthy("Health check timeout".to_string())
                        }
                    };

                    // Update health status
                    let mut health_status_guard = health_status.write().await;
                    if let Some(status) = health_status_guard.get_mut(&plugin_name) {
                        status.current_health = health.clone();
                        status.last_check = Some(Instant::now());

                        match health {
                            PluginHealth::Healthy => {
                                status.consecutive_successes += 1;
                                status.consecutive_failures = 0;
                                status.last_error = None;
                            }
                            PluginHealth::Degraded(msg) => {
                                status.consecutive_failures += 1;
                                status.consecutive_successes = 0;
                                status.last_error = Some(msg);
                            }
                            PluginHealth::Unhealthy(msg) => {
                                status.consecutive_failures += 1;
                                status.consecutive_successes = 0;
                                status.last_error = Some(msg);
                            }
                            PluginHealth::Unknown => {
                                // No change in counters
                            }
                        }

                        debug!(
                            "Plugin {} health: {} (failures: {}, successes: {})",
                            plugin_name,
                            status.current_health,
                            status.consecutive_failures,
                            status.consecutive_successes
                        );
                    }
                }
            }
        });

        Ok(())
    }

    /// Stop health monitoring
    pub async fn stop(&self) {
        let mut running = self.running.write().await;
        *running = false;
        info!("Health monitor stopped");
    }

    /// Get health status for all plugins
    pub async fn get_all_health_status(&self) -> std::collections::HashMap<String, PluginHealthStatus> {
        let health_status = self.health_status.read().await;
        health_status.clone()
    }

    /// Get health status for a specific plugin
    pub async fn get_health_status(&self, plugin_name: &str) -> Option<PluginHealthStatus> {
        let health_status = self.health_status.read().await;
        health_status.get(plugin_name).cloned()
    }

    /// Check if a plugin should be considered unhealthy based on threshold
    pub async fn is_plugin_unhealthy(&self, plugin_name: &str) -> bool {
        if let Some(status) = self.get_health_status(plugin_name).await {
            status.consecutive_failures >= self.config.failure_threshold
        } else {
            false
        }
    }

    /// Check if a plugin should be considered recovered based on threshold
    pub async fn is_plugin_recovered(&self, plugin_name: &str) -> bool {
        if let Some(status) = self.get_health_status(plugin_name).await {
            status.consecutive_successes >= self.config.recovery_threshold
        } else {
            false
        }
    }

    /// Get a summary of all plugin health
    pub async fn health_summary(&self) -> HealthSummary {
        let health_status = self.get_all_health_status().await;
        let mut healthy = 0;
        let mut degraded = 0;
        let mut unhealthy = 0;
        let mut unknown = 0;

        for status in health_status.values() {
            match status.current_health {
                PluginHealth::Healthy => healthy += 1,
                PluginHealth::Degraded(_) => degraded += 1,
                PluginHealth::Unhealthy(_) => unhealthy += 1,
                PluginHealth::Unknown => unknown += 1,
            }
        }

        HealthSummary {
            total: health_status.len(),
            healthy,
            degraded,
            unhealthy,
            unknown,
        }
    }
}

impl Default for HealthMonitor {
    fn default() -> Self {
        Self::new(HealthMonitorConfig::default())
    }
}

/// Health summary for all monitored plugins
#[derive(Debug, Clone)]
pub struct HealthSummary {
    pub total: usize,
    pub healthy: usize,
    pub degraded: usize,
    pub unhealthy: usize,
    pub unknown: usize,
}

impl HealthSummary {
    pub fn all_healthy(&self) -> bool {
        self.total > 0 && self.healthy == self.total
    }

    pub fn has_unhealthy(&self) -> bool {
        self.unhealthy > 0
    }
}
