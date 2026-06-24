# Janus-Hub Task Index

This index provides a summary of all stories for the Janus-Hub PRD implementation.

## Phase 01: Foundation and Core Infrastructure

| Story ID | Story Title | Branch | Dependencies | Parallel-safe | Modules | Status |
| -------- | ----------- | ------ | ------------ | ------------- | ------- | ------ |
| 01-001 | Project Setup and Monorepo Structure | feature/current/janus-hub/story-01-001-project-setup | None | Parallel-safe: true | root | [x] Done |
| 01-002 | Core Database Schema and Models | feature/current/janus-hub/story-01-002-database-schema | None | Parallel-safe: true | packages/core | [x] Done |
| 01-003 | Basic Plugin Interface System | feature/current/janus-hub/story-01-003-plugin-interface | None | Parallel-safe: true | packages/plugin-interface | [x] Done |
| 01-004 | Logging System Foundation | feature/current/janus-hub/story-01-004-logging-system | None | Parallel-safe: true | packages/logging | [x] Done |

## Phase 02: Core Inference Proxy

| Story ID | Story Title | Branch | Dependencies | Parallel-safe | Modules | Status |
| -------- | ----------- | ------ | ------------ | ------------- | ------- | ------ |
| 02-001 | HTTP Proxy Server with Axum | feature/current/janus-hub/story-02-001-http-proxy | 01-001, 01-004 | Parallel-safe: true | apps/proxy | [x] Done |
| 02-002 | Protocol Translation Engine | feature/current/janus-hub/story-02-002-protocol-translation | 01-002 | Parallel-safe: true | packages/core | [x] Done |
| 02-003 | Streaming Support (SSE/WebSocket) | feature/current/janus-hub/story-02-003-streaming | 02-001 | Parallel-safe: true | apps/proxy | [x] Done |

## Phase 03: GraphQL API and Authentication

| Story ID | Story Title | Branch | Dependencies | Parallel-safe | Modules | Status |
| -------- | ----------- | ------ | ------------ | ------------- | ------- | ------ |
| 03-001 | GraphQL Schema and API Setup | feature/current/janus-hub/story-03-001-graphql-api | 02-001 | Parallel-safe: true | apps/proxy | [~] In-Progress |
| 03-002 | Authentication Plugin System | feature/current/janus-hub/story-03-002-auth-plugin | 01-003 | Parallel-safe: true | packages/core | [ ] Todo |
| 03-003 | Authorization Framework | feature/current/janus-hub/story-03-003-authorization | 03-002 | Parallel-safe: true | packages/core | [ ] Todo |

## Phase 04: AI Agent Event Processing

| Story ID | Story Title | Branch | Dependencies | Parallel-safe | Modules | Status |
| -------- | ----------- | ------ | ------------ | ------------- | ------- | ------ |
| 04-001 | Event Ingestion Webhook | feature/current/janus-hub/story-04-001-event-webhook | 03-001 | Parallel-safe: true | packages/event-processor | [ ] Todo |
| 04-002 | Async Event Queue Processing | feature/current/janus-hub/story-04-002-event-queue | 04-001 | Parallel-safe: true | packages/event-processor | [ ] Todo |
| 04-003 | Event Stub Deployment System | feature/current/janus-hub/story-04-003-event-stubs | 04-002 | Parallel-safe: true | packages/event-processor | [ ] Todo |
| 04-004 | Pluggable Event Handlers | feature/current/janus-hub/story-04-004-event-handlers | 01-003, 04-002 | Parallel-safe: true | packages/event-processor | [ ] Todo |

## Phase 05: Task Management System

| Story ID | Story Title | Branch | Dependencies | Parallel-safe | Modules | Status |
| -------- | ----------- | ------ | ------------ | ------------- | ------- | ------ |
| 05-001 | Markdown Task File Management | feature/current/janus-hub/story-05-001-task-files | 01-002 | Parallel-safe: true | packages/task-manager | [ ] Todo |
| 05-002 | GraphQL Task API | feature/current/janus-hub/story-05-002-task-api | 03-001, 05-001 | Parallel-safe: true | packages/task-manager | [ ] Todo |

## Phase 06: Resource Registry and Integrations

| Story ID | Story Title | Branch | Dependencies | Parallel-safe | Modules | Status |
| -------- | ----------- | ------ | ------------ | ------------- | ------- | ------ |
| 06-001 | MCP Tool Registry | feature/current/janus-hub/story-06-001-mcp-registry | 01-002 | Parallel-safe: true | packages/core | [ ] Todo |
| 06-002 | Skills Registry with Versioning | feature/current/janus-hub/story-06-002-skills-registry | 06-001 | Parallel-safe: true | packages/core | [ ] Todo |
| 06-003 | AI Agent Plugin Integrations | feature/current/janus-hub/story-06-003-ai-integrations | 01-003, 06-001 | Parallel-safe: true | packages/core | [ ] Todo |

## Phase 07: Harness Processing and Notification

| Story ID | Story Title | Branch | Dependencies | Parallel-safe | Modules | Status |
| -------- | ----------- | ------ | ------------ | ------------- | ------- | ------ |
| 07-001 | Harness Engine Core | feature/current/janus-hub/story-07-001-harness-engine | 01-003 | Parallel-safe: true | packages/harness-engine | [ ] Todo |
| 07-002 | Harness Subroutines System | feature/current/janus-hub/story-07-002-subroutines | 07-001 | Parallel-safe: true | packages/harness-engine | [ ] Todo |
| 07-003 | Notification Plugin System | feature/current/janus-hub/story-07-003-notification | 01-003 | Parallel-safe: true | packages/notification | [ ] Todo |

## Phase 08: User Interfaces

| Story ID | Story Title | Branch | Dependencies | Parallel-safe | Modules | Status |
| -------- | ----------- | ------ | ------------ | ------------- | ------- | ------ |
| 08-001 | TUI Implementation | feature/current/janus-hub/story-08-001-tui | 03-001, 05-002 | Parallel-safe: false | apps/proxy | [ ] Todo |
| 08-002 | Web UI Foundation (Phase 2) | feature/current/janus-hub/story-08-002-web-ui | 03-001, 05-002 | Parallel-safe: false | apps/web | [ ] Todo |

## Summary

- **Total Stories**: 22
- **Total Phases**: 8
- **Estimated Duration**: ~8 weeks (based on story due dates)
- **Critical Path**: 01-001 → 02-001 → 03-001 → 04-001 → 04-002 → 05-002 → 08-001

## Notes

- All stories within the same phase can be developed in parallel using Git worktrees
- Phase 08 stories are marked as not parallel-safe as they represent the final integration phase
- Web UI (08-002) is marked as SHOULD priority as it's a Phase 2 feature
- The critical path shows the minimum sequence of stories that must be completed for a functional platform
