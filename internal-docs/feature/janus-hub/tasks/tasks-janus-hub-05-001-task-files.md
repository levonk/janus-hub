---
story_id: "05-001"
story_title: "Markdown Task File Management"
story_name: "task-files"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 5
parallel_id: 1
branch: "feature/current/janus-hub/story-05-001-task-files"
status: "todo"
assignee: ""
reviewer: ""
dependencies: ["01-002"]
parallel_safe: true
modules: ["packages/task-manager"]
priority: "MUST"
risk_level: "medium"
tags: ["feat", "backend", "tasks"]
due: "2026-07-29"
created_at: "2026-06-22"
updated_at: "2026-06-22"
---

## Summary

Implement local markdown file task management system with task creation as markdown files with frontmatter, hierarchical task organization, subtask support, status management, tagging, dependencies, and assignment.

## Sub-Tasks

- [ ] Define task file schema (frontmatter fields, markdown body)
- [ ] Implement task file creation and parsing
- [ ] Add hierarchical task organization (parent-child relationships)
- [ ] Implement subtask support within task files
- [ ] Add task status management (pending, in_progress, review, completed, blocked)
- [ ] Implement task tagging and categorization in frontmatter
- [ ] Add task dependency tracking
- [ ] Implement task assignment and ownership
- [ ] Create task file validation (frontmatter, markdown)
- [ ] Implement task file watching for changes
- [ ] Add task file search and filtering
- [ ] Create task file migration and backup utilities
- [ ] Implement task file conflict resolution
- [ ] Write unit tests for task file operations
- [ ] Document task file format and usage

## Relevant Files

- `packages/task-manager/src/files/mod.rs` — Task files module
- `packages/task-manager/src/files/schema.rs` — Task file schema
- `packages/task-manager/src/files/parser.rs` — Frontmatter and markdown parser
- `packages/task-manager/src/files/hierarchy.rs` — Hierarchical organization
- `packages/task-manager/src/files/subtasks.rs` — Subtask management
- `packages/task-manager/src/files/status.rs` — Status management
- `packages/task-manager/src/files/tags.rs` — Tagging system
- `packages/task-manager/src/files/dependencies.rs` — Dependency tracking
- `packages/task-manager/src/files/validation.rs` — File validation
- `packages/task-manager/src/files/watcher.rs` — File system watcher
- `packages/task-manager/src/files/search.rs` — Search and filtering
- `packages/task-manager/Cargo.toml` — Task manager dependencies
- `tasks/` — Local markdown task files directory

## Acceptance Criteria

- [ ] Task files created with proper frontmatter
- [ ] Frontmatter and markdown parsed correctly
- [ ] Parent-child relationships maintained
- [ ] Subtasks supported within task files
- [ ] Task status transitions validated
- [ ] Tags and categories stored and retrieved
- [ ] Dependencies tracked and validated
- [ ] Assignment and ownership managed
- [ ] File validation catches errors
- [ ] File watcher detects changes
- [ ] Search and filtering work correctly
- [ ] Unit tests cover file operations
- [ ] Task file format documented

## Test Plan

- Unit: `cargo test --package task-manager --lib files`
- Integration: Test with actual markdown files
- Validation: Test frontmatter validation

## Observability

- Task file creation/modification metrics
- Task status transition metrics
- File watcher event metrics
- Search performance metrics

## Compliance

- Task file retention policies enforced
- Task file backup documented
- Conflict resolution documented

## Risks & Mitigations

- Risk: File corruption — Mitigation: Validation, backups
- Risk: File system limitations — Mitigation: Error handling, graceful degradation

## Dependencies

- 01-002: Database Schema (task metadata stored in database)

## Notes

- Use serde for frontmatter parsing
- Consider using pulldown-cmark for markdown parsing
- File watching should use notify crate
- Task file format should be human-readable and version-control friendly
