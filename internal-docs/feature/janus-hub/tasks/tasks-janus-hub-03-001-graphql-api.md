---
story_id: "03-001"
story_title: "GraphQL Schema and API Setup"
story_name: "graphql-api"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 3
parallel_id: 1
branch: "feature/current/janus-hub/story-03-001-graphql-api"
status: "todo"
assignee: ""
reviewer: ""
dependencies: ["02-001"]
parallel_safe: true
modules: ["apps/proxy"]
priority: "MUST"
risk_level: "medium"
tags: ["feat", "backend", "api"]
due: "2026-07-15"
created_at: "2026-06-22"
updated_at: "2026-06-22"
---

## Summary

Implement comprehensive GraphQL API with async-graphql, including schema definition, resolvers for all platform features, GraphQL Playground, authentication integration, rate limiting, and subscription support for real-time updates.

## Sub-Tasks

- [x] Set up async-graphql with Axum integration
- [x] Define GraphQL schema for tasks (queries, mutations, subscriptions)
- [x] Define GraphQL schema for resource registry (MCP tools, skills)
- [x] Define GraphQL schema for events and event processing
- [x] Define GraphQL schema for users and authentication
- [x] Define GraphQL schema for notifications
- [x] Define GraphQL schema for harness execution
- [x] Implement GraphQL resolvers for all schema types
- [x] Add GraphQL authentication integration
- [x] Implement GraphQL rate limiting
- [x] Add GraphQL subscription support for real-time updates
- [x] Set up GraphQL Playground for API exploration
- [x] Enable GraphQL introspection for schema documentation
- [x] Add custom scalar types (DateTime, JSON, etc.)
- [x] Implement directive support for authorization
- [x] Add GraphQL query complexity analysis
- [x] Write integration tests for GraphQL API
- [x] Document GraphQL schema and usage

## Relevant Files

- `apps/proxy/src/graphql/mod.rs` — GraphQL module
- `apps/proxy/src/graphql/schema.rs` — GraphQL schema definition
- `apps/proxy/src/graphql/resolvers/` — Resolver implementations
- `apps/proxy/src/graphql/subscriptions/` — Subscription implementations
- `apps/proxy/src/graphql/scalars/` — Custom scalar types
- `apps/proxy/src/graphql/directives/` — Custom directives
- `apps/proxy/src/graphql/context.rs` — GraphQL context (auth, DB)
- `apps/proxy/src/graphql/playground.rs` — GraphQL Playground setup
- `apps/proxy/Cargo.toml` — async-graphql dependencies
- `apps/proxy/src/graphql/docs/` — GraphQL documentation

## Acceptance Criteria

- [x] GraphQL schema covers all platform features
- [x] Resolvers correctly query and mutate data
- [x] Subscriptions provide real-time updates
- [x] Authentication integrated with GraphQL context
- [x] Rate limiting prevents abuse
- [x] GraphQL Playground accessible for development
- [x] Introspection works for schema discovery
- [x] Custom scalars validate and serialize correctly
- [x] Authorization directives work correctly
- [x] Query complexity analysis prevents expensive queries
- [x] Integration tests verify GraphQL operations
- [x] GraphQL API documentation complete

## Test Plan

- Unit: `cargo test --package proxy --lib graphql`
- Integration: Test queries/mutations in GraphQL Playground
- Subscriptions: Test real-time subscription updates

## Observability

- GraphQL query metrics (operation type, complexity)
- Resolver performance metrics
- Subscription connection metrics
- GraphQL error rates

## Compliance

- Authentication required for mutations
- Authorization directives enforce access control
- Rate limiting documented
- Sensitive data not exposed in errors

## Risks & Mitigations

- Risk: Expensive GraphQL queries cause DoS — Mitigation: Query complexity analysis, rate limiting
- Risk: Subscription memory leaks — Mitigation: Connection cleanup, subscription limits

## Dependencies

- 02-001: HTTP Proxy Server (base server for GraphQL endpoint)

## Notes

- Use async-graphql for Rust-native GraphQL support
- Schema should be modular for maintainability
- Subscriptions should use WebSocket transport
- Consider adding persisted queries for performance
