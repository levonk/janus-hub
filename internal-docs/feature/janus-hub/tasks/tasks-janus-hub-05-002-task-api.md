---
story_id: "05-002"
story_title: "GraphQL Task API"
story_name: "task-api"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 5
parallel_id: 2
branch: "feature/current/janus-hub/story-05-002-task-api"
status: "todo"
assignee: ""
reviewer: ""
dependencies: ["03-001", "05-001"]
parallel_safe: true
modules: ["packages/task-manager"]
priority: "MUST"
risk_level: "medium"
tags: ["feat", "backend", "api"]
due: "2026-07-29"
created_at: "2026-06-22"
updated_at: "2026-06-22"
---

## Summary

Implement GraphQL API for task CRUD operations, task query and filtering, task history and audit trail, task metrics and reporting, and real-time task updates via GraphQL subscriptions.

## Sub-Tasks

- [ ] Define GraphQL schema for tasks (Task, Subtask, Status, Tag)
- [ ] Implement GraphQL queries for task retrieval (getTask, listTasks, searchTasks)
- [ ] Implement GraphQL mutations for task operations (createTask, updateTask, deleteTask)
- [ ] Add task filtering and sorting in queries
- [ ] Implement task history and audit trail queries
- [ ] Add task metrics and reporting queries
- [ ] Implement GraphQL subscriptions for real-time task updates
- [ ] Add task dependency queries and mutations
- [ ] Implement task assignment mutations
- [ ] Add task status transition mutations
- [ ] Create task search with full-text support
- [ ] Implement task bulk operations
- [ ] Add task export/import functionality
- [ ] Write integration tests for GraphQL task API
- [ ] Document GraphQL task API usage

## Relevant Files

- `packages/task-manager/src/graphql/mod.rs` — GraphQL module
- `packages/task-manager/src/graphql/schema.rs` — Task GraphQL schema
- `packages/task-manager/src/graphql/queries.rs` — Task query resolvers
- `packages/task-manager/src/graphql/mutations.rs` — Task mutation resolvers
- `packages/task-manager/src/graphql/subscriptions.rs` — Task subscriptions
- `packages/task-manager/src/graphql/filters.rs` — Task filtering logic
- `packages/task-manager/src/graphql/history.rs` — Task history queries
- `packages/task-manager/src/graphql/metrics.rs` — Task metrics queries
- `packages/task-manager/src/graphql/search.rs` — Task search
- `packages/task-manager/Cargo.toml` — GraphQL dependencies
- `packages/task-manager/src/graphql/docs/` — GraphQL documentation

## Acceptance Criteria

- [ ] GraphQL schema covers all task operations
- [ ] Queries retrieve tasks with filtering and sorting
- [ ] Mutations create, update, delete tasks correctly
- [ ] Task history and audit trail accessible
- [ ] Task metrics and reporting queries work
- [ ] Subscriptions provide real-time task updates
- [ ] Task dependencies managed via API
- [ ] Task assignment operations work
- [ ] Status transitions validated
- [ ] Search returns relevant results
- [ ] Bulk operations improve efficiency
- [ ] Export/import preserves task data
- [ ] Integration tests verify API behavior
- [ ] GraphQL API documented

## Test Plan

- Unit: `cargo test --package task-manager --lib graphql`
- Integration: Test GraphQL queries/mutations
- Subscriptions: Test real-time task updates

## Observability

- GraphQL query metrics (count, latency)
- Task operation metrics
- Subscription connection metrics
- Search performance metrics

## Compliance

- Task operations logged for audit
- Access control enforced via authorization
- Task export/import validated
- Sensitive task data protected

## Risks & Mitigations

- Risk: Complex queries cause performance issues — Mitigation: Query complexity analysis, pagination
- Risk: Subscription memory leaks — Mitigation: Connection cleanup, subscription limits

## Dependencies

- 03-001: GraphQL API (uses GraphQL infrastructure)
- 05-001: Markdown Task File Management (API operates on task files)

## Notes

- Use cursor-based pagination for task lists
- Subscriptions should use WebSocket transport
- Consider adding task templates for common task types
- Search should support fuzzy matching
