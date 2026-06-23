# Plugin Development Guide

This guide explains how to develop plugins for the Janus-Hub platform using the plugin interface system.

## Overview

Janus-Hub uses a pluggable architecture that allows developers to extend the platform with custom functionality. Plugins can be used for:

- AI agent integrations
- Authentication providers
- Logging systems
- Notification handlers
- Event processors
- Custom protocols

## Plugin Structure

A plugin consists of:

1. **Plugin Manifest** (`plugin.yaml` or `plugin.json`) - Metadata and configuration
2. **Plugin Library** - Compiled Rust library implementing the `Plugin` trait
3. **Configuration** - Optional configuration files

## Creating a Plugin

### 1. Create a New Rust Project

```bash
cargo new --lib my-plugin
cd my-plugin
```

### 2. Configure Cargo.toml

```toml
[package]
name = "my-plugin"
version = "0.1.0"
edition = "2021"
crate-type = ["cdylib"]

[dependencies]
janus-hub-plugin-interface = { path = "../../packages/plugin-interface" }
tokio = { version = "1.0", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
async-trait = "0.1"
```

### 3. Implement the Plugin Trait

```rust
use async_trait::async_trait;
use janus_hub_plugin_interface::{
    Plugin, PluginCapability, PluginError, PluginHealth, PluginMetadata, PluginState,
};
use std::collections::HashMap;

pub struct MyPlugin {
    metadata: PluginMetadata,
    state: PluginState,
}

impl MyPlugin {
    pub fn new() -> Self {
        let metadata = PluginMetadata::new(
            "my-plugin".to_string(),
            "0.1.0".to_string(),
            "Your Name".to_string(),
            "Plugin description".to_string(),
            "MIT".to_string(),
        );

        Self {
            metadata,
            state: PluginState::Unloaded,
        }
    }
}

#[async_trait]
impl Plugin for MyPlugin {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    async fn load(&mut self) -> Result<(), PluginError> {
        // Load plugin resources
        self.state = PluginState::Loaded;
        Ok(())
    }

    async fn initialize(&mut self, config: serde_json::Value) -> Result<(), PluginError> {
        // Initialize with configuration
        self.state = PluginState::Ready;
        Ok(())
    }

    async fn shutdown(&mut self) -> Result<(), PluginError> {
        // Cleanup resources
        self.state = PluginState::Unloaded;
        Ok(())
    }

    async fn health_check(&self) -> Result<PluginHealth, PluginError> {
        // Return plugin health status
        Ok(PluginHealth::Healthy)
    }

    fn state(&self) -> PluginState {
        self.state.clone()
    }

    fn capabilities(&self) -> Vec<PluginCapability> {
        vec![]
    }
}

// Export the plugin creator function
#[no_mangle]
pub extern "C" fn plugin_create() -> *mut dyn Plugin {
    let plugin = MyPlugin::new();
    Box::into_raw(Box::new(plugin))
}
```

### 4. Create Plugin Manifest

Create a `plugin.yaml` file:

```yaml
name: my-plugin
version: 0.1.0
author: Your Name
description: Plugin description
license: MIT
homepage: https://example.com
repository: https://github.com/user/repo
entry_point: ../../target/debug/libmy_plugin.dylib
capabilities:
  - name: my-capability
    version: 1.0.0
    description: Capability description
    parameters:
      param1: string
dependencies: []
config_schema:
  type: object
  properties:
    setting1:
      type: string
      default: "default value"
hot_reload: true
```

### 5. Build the Plugin

```bash
cargo build
```

## Plugin Lifecycle

The plugin lifecycle consists of the following states:

1. **Unloaded** - Plugin is not loaded
2. **Loading** - Plugin is being loaded
3. **Loaded** - Plugin is loaded but not initialized
4. **Initializing** - Plugin is being initialized
5. **Ready** - Plugin is ready to use
6. **Running** - Plugin is actively running
7. **ShuttingDown** - Plugin is shutting down
8. **Error** - Plugin encountered an error

## Plugin Communication

Plugins can communicate with each other using the communication system:

```rust
async fn handle_message(&mut self, message: serde_json::Value) -> Result<serde_json::Value, PluginError> {
    // Process incoming message
    let response = serde_json::json!({
        "status": "success",
        "data": "processed"
    });

    Ok(response)
}
```

## Plugin Configuration

Plugins can be configured using YAML or JSON files:

```yaml
enabled: true
config:
  setting1: "value1"
  setting2: 42
environment:
  API_KEY: "your-api-key"
```

## Plugin Health

Plugins should implement health checks to report their status:

```rust
async fn health_check(&self) -> Result<PluginHealth, PluginError> {
    match self.state {
        PluginState::Ready | PluginState::Running => Ok(PluginHealth::Healthy),
        PluginState::Error(ref msg) => Ok(PluginHealth::Unhealthy(msg.clone())),
        _ => Ok(PluginHealth::Unknown),
    }
}
```

## Plugin Dependencies

Plugins can declare dependencies in their manifest:

```yaml
dependencies:
  - other-plugin
  - another-plugin
```

## Hot Reload

Plugins support hot reload when configured:

```yaml
hot_reload: true
```

## Security Considerations

1. **Input Validation**: Always validate plugin inputs
2. **Error Handling**: Implement proper error handling
3. **Resource Limits**: Monitor resource usage
4. **Sandboxing**: Consider using WASM for isolation
5. **Dependencies**: Keep dependencies minimal and audited

## Testing Plugins

Write unit tests for your plugin:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_plugin_load() {
        let mut plugin = MyPlugin::new();
        assert!(plugin.load().await.is_ok());
    }
}
```

## Example Plugin

See `examples/plugins/example-plugin/` for a complete example plugin implementation.

## Troubleshooting

### Plugin fails to load
- Check that the entry point path is correct
- Verify the library was built successfully
- Ensure the `plugin_create` function is exported

### Plugin crashes
- Check the plugin logs
- Verify all dependencies are available
- Ensure proper error handling

### Health check fails
- Verify plugin state
- Check for initialization errors
- Review plugin configuration

## Best Practices

1. **Keep plugins simple** - Single responsibility
2. **Use async/await** - For I/O operations
3. **Handle errors gracefully** - Never panic
4. **Log appropriately** - Use tracing
5. **Document capabilities** - Clear descriptions
6. **Version properly** - Semantic versioning
7. **Test thoroughly** - Unit and integration tests
8. **Monitor performance** - Resource usage

## API Reference

See the Rust documentation for detailed API reference:

```bash
cargo doc --open
```

## Support

For issues and questions:
- GitHub Issues: https://github.com/levonk/janus-hub/issues
- Documentation: https://docs.janus-hub.dev
