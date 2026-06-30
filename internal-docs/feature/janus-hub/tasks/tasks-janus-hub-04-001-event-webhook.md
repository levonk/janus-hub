---
story_id: "04-001"
story_title: "Event Ingestion Webhook"
story_name: "event-webhook"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 4
parallel_id: 1
branch: "feature/current/janus-hub/story-04-001-event-webhook"
status: "in_progress"
assignee: ""
reviewer: ""
dependencies: ["03-001"]
parallel_safe: true
modules: ["packages/event-processor"]
priority: "MUST"
risk_level: "medium"
tags: ["feat", "backend", "events"]
due: "2026-07-22"
created_at: "2026-06-22"
updated_at: "2026-06-22"
---

## Summary

Implement HTTP webhook endpoint for AI agent coding events with event validation, schema enforcement, event routing based on type and source, and support for Claude Code and Codex hooks.

## Sub-Tasks

- [x] Define event schema for AI agent coding hooks
- [~] Implement HTTP webhook endpoint for event ingestion
- [ ] Add event validation and schema enforcement
- [ ] Implement event routing based on event type and source
- [ ] Add support for Claude Code hooks (pre-tool-use, post-tool-use, session-start, session-end, etc.)
- [ ] Add support for Codex hooks and other AI agent hooks
- [ ] Implement event deduplication logic
- [ ] Add event idempotency handling
- [ ] Create event transformation and normalization
- [ ] Add webhook authentication and signature verification
- [ ] Implement event rate limiting
- [ ] Add event metadata extraction (source, timestamp, correlation ID)
- [ ] Create event persistence layer
- [ ] Write integration tests for webhook endpoint
- [ ] Document event schema and webhook usage

## Relevant Files

- `packages/event-processor/src/ingestion/mod.rs` — Event ingestion module
- `packages/event-processor/src/ingestion/webhook.rs` — Webhook endpoint
- `packages/event-processor/src/ingestion/validation.rs` — Event validation
- `packages/event-processor/src/ingestion/routing.rs` — Event routing
- `packages/event-processor/src/schema/claude.rs` — Claude Code event schemas
- `packages/event-processor/src/schema/codex.rs` — Codex event schemas
- `packages/event-processor/src/schema/common.rs` — Common event structures
- `packages/event-processor/src/ingestion/dedup.rs` — Event deduplication
- `packages/event-processor/src/ingestion/auth.rs` — Webhook authentication
- `packages/event-processor/Cargo.toml` — Event processor dependencies
- `config/events.yaml` — Event configuration

## Acceptance Criteria

- [ ] Webhook endpoint accepts HTTP POST requests
- [ ] Event validation rejects invalid event schemas
- [ ] Event routing directs events to correct handlers
- [ ] Claude Code hooks are supported and validated
- [ ] Codex hooks are supported and validated
- [ ] Event deduplication prevents duplicate processing
- [ ] Idempotency handling allows safe retries
- [ ] Webhook authentication verifies event sources
- [ ] Rate limiting prevents webhook abuse
- [ ] Event metadata extracted and stored
- [ ] Integration tests verify webhook behavior
- [ ] Event schema documentation complete

## Test Plan

- Unit: `cargo test --package event-processor --lib ingestion`
- Integration: Test webhook with sample Claude Code events
- Validation: Test event schema validation

## Observability

- Webhook request metrics (count, latency, errors)
- Event validation metrics
- Event routing metrics
- Deduplication metrics

## Compliance

- Webhook authentication enforced
- Event validation prevents malformed data
- Rate limiting documented
- Event retention policies enforced

## Risks & Mitigations

- Risk: Webhook spam — Mitigation: Rate limiting, authentication
- Risk: Invalid event schemas — Mitigation: Strict validation, schema versioning

## Dependencies

- 03-001: GraphQL API (webhook may expose GraphQL mutations for events)

## Notes

- Event schema should be versioned for forward compatibility
- Consider adding webhook signature verification (HMAC)
- Event routing should support pluggable routing rules
- Claude Code hooks should match official hook specifications
