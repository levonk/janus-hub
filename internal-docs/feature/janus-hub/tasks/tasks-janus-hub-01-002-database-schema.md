---
story_id: "01-002"
story_title: "Core Database Schema and Models"
story_name: "database-schema"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 1
parallel_id: 2
branch: "feature/current/janus-hub/story-01-002-database-schema"
status: "todo"
assignee: ""
reviewer: ""
dependencies: []
parallel_safe: true
modules: ["packages/core"]
priority: "MUST"
risk_level: "medium"
tags: ["feat", "backend", "database"]
due: "2026-07-01"
created_at: "2026-06-22"
updated_at: "2026-06-22"
---

## Summary

Design and implement the core SQLite database schema with SQLx for task management, resource registry, event processing, and user management. Establish migration system and data access patterns.

## Sub-Tasks

- [ ] Design database schema for tasks (id, title, status, parent_id, tags, metadata)
- [ ] Design database schema for resource registry (MCP tools, skills, knowledge)
- [ ] Design database schema for event processing (events, event_stubs, handlers)
- [ ] Design database schema for users and authentication (users, sessions, tokens)
- [ ] Design database schema for notifications (notifications, notification_queue)
- [ ] Design database schema for harness execution (harnesses, harness_runs, state)
- [ ] Set up SQLx with SQLite database connection
- [ ] Create database migration system (sqlx-cli or custom)
- [ ] Implement initial migration with all core tables
- [ ] Create Rust models/structs for each database table
- [ ] Implement repository pattern for data access
- [ ] Add database connection pooling configuration
- [ ] Create database seeding scripts for development
- [ ] Add database health check endpoint
- [ ] Write unit tests for repository operations
- [ ] Document schema and relationships

## Relevant Files

- `packages/core/src/db/mod.rs` — Database module initialization
- `packages/core/src/db/connection.rs` — Database connection setup
- `packages/core/src/db/migrations/` — Database migration files
- `packages/core/src/db/models/` — Database model structs
- `packages/core/src/db/repositories/` — Repository implementations
- `packages/core/src/db/schema.rs` — Schema definitions
- `packages/core/Cargo.toml` — Add sqlx, sqlite dependencies
- `migrations/000_initial_schema.sql` — Initial SQL migration

## Acceptance Criteria

- [ ] All core tables created with proper relationships and indexes
- [ ] Migration system works for up and down migrations
- [ ] Repository pattern provides clean data access interface
- [ ] Database connection pooling configured
- [ ] Health check endpoint reports database status
- [ ] Unit tests cover basic CRUD operations
- [ ] Schema documentation complete

## Test Plan

- Unit: `cargo test --package core`
- Migration: `sqlx migrate run`
- Schema validation: Custom schema validation script

## Observability

- Database connection pool metrics
- Query performance metrics
- Migration execution logs

## Compliance

- Data retention policies documented
- PII handling guidelines in schema comments
- Backup and restore procedures documented

## Risks & Mitigations

- Risk: Schema changes require migrations — Mitigation: Design schema carefully upfront, use migration system
- Risk: SQLite limitations for concurrent writes — Mitigation: Use connection pooling, consider write-ahead logging

## Dependencies

None

## Notes

- Use SQLx for compile-time checked queries
- Design schema with future multi-tenancy in mind (add tenant_id fields)
- Consider adding audit tables for compliance
- Use foreign key constraints for data integrity
