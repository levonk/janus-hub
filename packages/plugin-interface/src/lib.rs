//! Janus-Hub Plugin Interface
//!
//! This crate provides the core plugin interface system for Janus-Hub,
//! enabling pluggable architecture for AI agents, authentication, logging,
//! notifications, and event handlers.

pub mod communication;
pub mod config;
pub mod dependency;
pub mod health;
pub mod hot_reload;
pub mod lifecycle;
pub mod loader;
pub mod metadata;
pub mod plugin;
pub mod registry;

pub use communication::{
    CommunicationProtocol, PluginCommunicationManager, PluginMessage, PluginMessageResponse,
};
pub use config::PluginConfigManager;
pub use dependency::DependencyResolver;
pub use health::{HealthMonitor, HealthMonitorConfig, HealthSummary, PluginHealthStatus};
pub use hot_reload::{HotReloadConfig, HotReloadManager};
pub use lifecycle::PluginLifecycleManager;
pub use loader::PluginLoader;
pub use metadata::{PluginConfig, PluginManifest};
pub use plugin::{Plugin, PluginCapability, PluginError, PluginHealth, PluginMetadata, PluginState};
pub use registry::PluginRegistry;

#[cfg(test)]
mod tests;
