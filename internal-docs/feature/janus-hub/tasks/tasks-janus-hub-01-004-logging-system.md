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

- [ ] Define abstract logging trait with log methods (debug, info, warn, error)
- [ ] Implement JSONC format logging with structured fields
- [ ] Implement enhanced Claude Code logging format
- [ ] Create local file logging backend
- [ ] Create SQLite database logging backend
- [ ] Implement custom logging backend interface
- [ ] Add log level management (debug, info, warn, error, trace)
- [ ] Implement log rotation and retention policies
- [ ] Add log aggregation support hooks
- [ ] Implement performance logging hooks
- [ ] Add error tracking integration
- [ ] Create logging configuration (YAML-based)
- [ ] Implement logging plugin system using plugin interface
- [ ] Add context injection for logs (request IDs, user IDs)
- [ ] Write unit tests for logging backends
- [ ] Document logging configuration and usage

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

- [ ] Logging trait defines all required log methods
- [ ] JSONC format produces valid JSONC output
- [ ] Claude Code format matches expected structure
- [ ] File backend writes logs to configured location
- [ ] SQLite backend stores logs in database
- [ ] Custom backend interface allows user implementations
- [ ] Log rotation works based on size and time
- [ ] Log levels filter output correctly
- [ ] Context injection adds metadata to logs
- [ ] Unit tests cover all backends
- [ ] Configuration documentation complete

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
