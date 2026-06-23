---
story_id: "01-004"
story_title: "Logging System Foundation"
story_name: "logging-system"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 1
parallel_id: 4
branch: "feature/current/janus-hub/story-01-004-logging-system"
status: "todo"
assignee: ""
reviewer: ""
dependencies: []
parallel_safe: true
modules: ["packages/logging"]
priority: "MUST"
risk_level: "low"
tags: ["feat", "backend", "observability"]
due: "2026-07-01"
created_at: "2026-06-22"
updated_at: "2026-06-22"
---

## Summary

Implement the pluggable logging system with JSONC format support, enhanced Claude Code logging format, and multiple backend support (file, SQLite, custom). Establish logging framework with log level management and rotation.

## Sub-Tasks

- [x] Define abstract logging trait with log methods (debug, info, warn, error)
- [x] Implement JSONC format logging with structured fields
- [x] Implement enhanced Claude Code logging format
- [x] Create local file logging backend
- [x] Create SQLite database logging backend
- [x] Implement custom logging backend interface
- [x] Add log level management (debug, info, warn, error, trace)
- [x] Implement log rotation and retention policies
- [x] Add log aggregation support hooks
- [x] Implement performance logging hooks
- [x] Add error tracking integration
- [x] Create logging configuration (YAML-based)
- [x] Implement logging plugin system using plugin interface
- [x] Add context injection for logs (request IDs, user IDs)
- [x] Write unit tests for logging backends
- [x] Document logging configuration and usage

## Relevant Files

- `packages/logging/src/lib.rs` — Logging library exports
- `packages/logging/src/logger.rs` — Core logger trait and implementation
- `packages/logging/src/formats/jsonc.rs` — JSONC format implementation
- `packages/logging/src/formats/claude.rs` — Claude Code format implementation
- `packages/logging/src/backends/file.rs` — File logging backend
- `packages/logging/src/backends/sqlite.rs` — SQLite logging backend
- `packages/logging/src/backends/custom.rs` — Custom backend interface
- `packages/logging/src/config.rs` — Logging configuration
- `packages/logging/src/rotation.rs` — Log rotation logic
- `packages/logging/Cargo.toml` — Logging dependencies
- `config/logging.yaml` — Default logging configuration

## Acceptance Criteria

- [x] Logging trait defines all required log methods
- [x] JSONC format produces valid JSONC output
- [x] Claude Code format matches expected structure
- [x] File backend writes logs to configured location
- [x] SQLite backend stores logs in database
- [x] Custom backend interface allows user implementations
- [x] Log rotation works based on size and time
- [x] Log levels filter output correctly
- [x] Context injection adds metadata to logs
- [x] Unit tests cover all backends
- [x] Configuration documentation complete

## Test Plan

- Unit: `cargo test --package logging`
- Format validation: Parse JSONC output to verify validity
- Backend integration: Test with actual file and SQLite

## Observability

- Log volume metrics
- Log error rate tracking
- Backend performance metrics

## Compliance

- PII redaction guidelines documented
- Log retention policies enforced
- Sensitive data handling documented

## Risks & Mitigations

- Risk: Log volume affects performance — Mitigation: Implement async logging, add rate limiting
- Risk: Sensitive data in logs — Mitigation: Add PII redaction, document data handling

## Dependencies

None

## Notes

- Use async logging to avoid blocking operations
- Claude Code format should match existing expectations
- Configuration should support per-component log levels
- Consider adding log sampling for high-volume scenarios
