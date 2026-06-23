# Janus-Hub Logging System Guide

## Overview

The Janus-Hub logging system provides a pluggable, async logging framework with multiple backends, log level management, and support for structured logging formats including JSONC and Claude Code format.

## Features

- **Multiple Log Backends**: File, SQLite, and custom backends
- **Structured Logging**: JSONC and Claude Code format support
- **Log Level Management**: Trace, Debug, Info, Warn, Error levels
- **Log Rotation**: Size and time-based rotation with retention policies
- **Context Injection**: Request IDs, user IDs, and custom context
- **Error Tracking**: Built-in PII redaction and error tracking integration
- **Plugin System**: Logging plugin compatible with Janus-Hub plugin interface
- **Aggregation Hooks**: Support for external log aggregation services

## Configuration

### YAML Configuration

Create a `config/logging.yaml` file:

```yaml
# Global log level (Trace, Debug, Info, Warn, Error)
global_level: "Info"

# Backend configurations
backends:
  - backend_type: "file"
    enabled: true
    config:
      path: "logs/janus-hub.log"
  
  - backend_type: "sqlite"
    enabled: false
    config:
      database_url: "sqlite:logs/janus-hub.db"

# Log rotation settings
rotation:
  enabled: true
  max_size_mb: 100
  max_age_days: 30
  max_files: 10

# Per-component log levels
component_levels:
  proxy: "Debug"
  core: "Info"
  plugin_interface: "Warn"
```

### Programmatic Configuration

```rust
use janus_hub_logging::{LoggingConfig, LogLevel};

let config = LoggingConfig::default();
let custom_config = LoggingConfig {
    global_level: LogLevel::Debug,
    backends: vec![/* backend configs */],
    rotation: RotationConfig::default(),
    component_levels: HashMap::new(),
};
```

## Usage

### Basic Logging

```rust
use janus_hub_logging::{Logger, LogLevel, LogEntry};
use janus_hub_logging::backends::FileBackend;
use std::collections::HashMap;
use std::path::PathBuf;

// Create a file backend
let backend = FileBackend::new(
    PathBuf::from("logs/app.log"),
    LogLevel::Info
)?;

// Log a message
let mut context = HashMap::new();
context.insert("user_id".to_string(), "12345".to_string());

let entry = LogEntry {
    timestamp: chrono::Utc::now(),
    level: LogLevel::Info,
    message: "User logged in".to_string(),
    context,
    module: Some("auth".to_string()),
    request_id: Some("req-abc123".to_string()),
    user_id: Some("12345".to_string()),
};

backend.log(entry).await?;
```

### Using the Logger Trait

```rust
use janus_hub_logging::Logger;

// The Logger trait provides convenience methods
backend.debug("Debug message", None).await?;
backend.info("Info message", None).await?;
backend.warn("Warning message", None).await?;
backend.error("Error message", None).await?;
backend.trace("Trace message", None).await?;
```

### SQLite Backend

```rust
use janus_hub_logging::backends::SqliteBackend;

let backend = SqliteBackend::new(
    "sqlite:logs/janus-hub.db",
    LogLevel::Info
).await?;

backend.info("Database log entry", None).await?;
```

### Custom Backend

```rust
use janus_hub_logging::backends::{CustomBackend, CustomLogHandler};

struct MyCustomHandler;

#[async_trait::async_trait]
impl CustomLogHandler for MyCustomHandler {
    async fn handle_log(&self, entry: &LogEntry) -> LogResult<()> {
        // Custom logging logic
        println!("Custom: {}", entry.message);
        Ok(())
    }
}

let handler = Box::new(MyCustomHandler);
let backend = CustomBackend::new(LogLevel::Info, handler);
```

### Log Rotation

```rust
use janus_hub_logging::{LogRotation, RotationConfig};

let rotation = LogRotation::new(
    RotationConfig::default(),
    PathBuf::from("logs/app.log")
);

// Check and rotate if needed
let rotated = rotation.check_and_rotate()?;
```

### Error Tracking

```rust
use janus_hub_logging::error_tracking::{ErrorTrackingManager, PiiRedactor};

let mut manager = ErrorTrackingManager::new();
let redactor = PiiRedactor::new();

// Redact PII from log messages
let safe_message = redactor.redact("Contact user@example.com");
// Returns: "Contact [REDACTED]"
```

### Plugin Integration

```rust
use janus_hub_logging::plugin::{LoggingPlugin, LoggingPluginFactory};

// Create a logging plugin
let plugin = LoggingPluginFactory::create_file_backend_plugin(
    PathBuf::from("logs/plugin.log"),
    LogLevel::Info
)?;

// Use as a Janus-Hub plugin
plugin.load().await?;
plugin.initialize(serde_json::json!({})).await?;
```

## Log Levels

Log levels are ordered from most verbose to least verbose:

1. **Trace** - Most detailed information
2. **Debug** - Debugging information
3. **Info** - General informational messages
4. **Warn** - Warning messages
5. **Error** - Error messages

Only logs at or above the configured level will be output.

## Log Formats

### JSONC Format

JSONC (JSON with Comments) format for structured logging:

```json
{
  "timestamp": "2026-06-23T12:00:00Z",
  "level": "INFO",
  "message": "User logged in",
  "context": {
    "user_id": "12345"
  },
  "module": "auth",
  "request_id": "req-abc123"
}
```

### Claude Code Format

Enhanced format for Claude Code integration:

```json
{
  "@type": "log",
  "@version": "1.0",
  "timestamp": "2026-06-23T12:00:00Z",
  "level": "INFO",
  "message": "User logged in",
  "agent": "janus-hub",
  "session_id": "uuid-here",
  "context": {
    "user_id": "12345"
  }
}
```

## Testing

Run logging tests:

```bash
cargo test --package janus-hub-logging
```

## Best Practices

1. **Use appropriate log levels**: Debug for development, Info for production, Error for critical issues
2. **Include context**: Add request IDs, user IDs, and relevant metadata
3. **Rotate logs**: Enable log rotation to prevent disk space issues
4. **Redact PII**: Use PII redaction for sensitive data
5. **Structure logs**: Use structured formats for better log analysis
6. **Monitor log volume**: Set appropriate log levels to avoid performance impact

## Performance Considerations

- Use async logging to avoid blocking operations
- Consider log sampling for high-volume scenarios
- Set appropriate log levels for production
- Monitor log file sizes and rotation frequency
- Use SQLite backend for queryable logs when needed

## Troubleshooting

### Logs not appearing

1. Check log level configuration
2. Verify backend is enabled
3. Check file permissions for file backend
4. Verify database connection for SQLite backend

### Performance issues

1. Reduce log level (e.g., from Debug to Info)
2. Enable log rotation
3. Consider async aggregation hooks
4. Monitor log volume

### PII in logs

1. Enable PII redaction
2. Review context injection
3. Use custom redaction patterns
4. Audit log content regularly
