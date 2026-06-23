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

- [x] Design database schema for tasks (id, title, status, parent_id, tags, metadata)
- [x] Design database schema for resource registry (MCP tools, skills, knowledge)
- [x] Design database schema for event processing (events, event_stubs, handlers)
- [x] Design database schema for users and authentication (users, sessions, tokens)
- [x] Design database schema for notifications (notifications, notification_queue)
- [x] Design database schema for harness execution (harnesses, harness_runs, state)
- [x] Set up SQLx with SQLite database connection
- [x] Create database migration system (sqlx-cli or custom)
- [x] Implement initial migration with all core tables
- [x] Create Rust models/structs for each database table
- [x] Implement repository pattern for data access
- [x] Add database connection pooling configuration
- [x] Create database seeding scripts for development
- [x] Add database health check endpoint
- [x] Write unit tests for repository operations
- [x] Document schema and relationships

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

- [x] All core tables created with proper relationships and indexes
- [x] Migration system works for up and down migrations
- [x] Repository pattern provides clean data access interface
- [x] Database connection pooling configured
- [x] Health check endpoint reports database status
- [x] Unit tests cover basic CRUD operations
- [x] Schema documentation complete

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
