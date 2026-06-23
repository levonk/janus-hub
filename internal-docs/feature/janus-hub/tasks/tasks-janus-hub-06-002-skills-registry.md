---
story_id: "06-002"
story_title: "Skills Registry with Versioning"
story_name: "skills-registry"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 6
parallel_id: 2
branch: "feature/current/janus-hub/story-06-002-skills-registry"
status: "todo"
assignee: ""
reviewer: ""
dependencies: ["06-001"]
parallel_safe: true
modules: ["packages/core"]
priority: "MUST"
risk_level: "medium"
tags: ["feat", "backend", "registry"]
due: "2026-08-05"
created_at: "2026-06-22"
updated_at: "2026-06-22"
---

## Summary

Implement skills registry with versioning support, skill registration and discovery, metadata management, documentation, search and querying, dependency tracking, lifecycle management, and access control.

## Sub-Tasks

- [ ] Define skill schema (name, version, capabilities, metadata)
- [ ] Implement skill registration API
- [ ] Add skill discovery and listing
- [ ] Implement skill versioning system
- [ ] Create skill metadata management
- [ ] Add skill documentation storage
- [ ] Implement skill search and querying
- [ ] Add skill dependency tracking
- [ ] Implement skill lifecycle management (register, deprecate, retire)
- [ ] Create skill access control
- [ ] Add skill usage analytics
- [ ] Implement skill validation and testing
- [ ] Create skill compatibility checking
- [ ] Write unit tests for skills registry operations
- [ ] Document skill registration and usage

## Relevant Files

- `packages/core/src/registry/skills/mod.rs` — Skills registry module
- `packages/core/src/registry/skills/schema.rs` — Skill schema
- `packages/core/src/registry/skills/registration.rs` — Skill registration
- `packages/core/src/registry/skills/discovery.rs` — Skill discovery
- `packages/core/src/registry/skills/versioning.rs` — Versioning system
- `packages/core/src/registry/skills/metadata.rs` — Metadata management
- `packages/core/src/registry/skills/search.rs` — Search and querying
- `packages/core/src/registry/skills/lifecycle.rs` — Lifecycle management
- `packages/core/src/registry/skills/access.rs` — Access control
- `packages/core/src/registry/skills/validation.rs` — Skill validation
- `packages/core/Cargo.toml` — Skills registry dependencies
- `config/skills.yaml` — Skills registry configuration

## Acceptance Criteria

- [ ] Skills registered with proper schema
- [ ] Discovery API lists available skills
- [ ] Versioning supports multiple skill versions
- [ ] Metadata stored and retrieved correctly
- [ ] Search returns relevant skills
- [ ] Dependency tracking works
- [ ] Lifecycle management handles deprecation
- [ ] Access control enforced
- [ ] Usage analytics collected
- [ ] Validation catches invalid skills
- [ ] Compatibility checking works
- [ ] Unit tests cover registry operations
- [ ] Skill registration documented

## Test Plan

- Unit: `cargo test --package core --lib registry::skills`
- Integration: Test skill registration and discovery
- Versioning: Test skill version compatibility

## Observability

- Skill registration metrics
- Skill usage metrics
- Version adoption metrics
- Search performance metrics

## Compliance

- Skill access control enforced
- Skill usage logged for audit
- Skill validation prevents malicious skills
- Skill deprecation documented

## Risks & Mitigations

- Risk: Skill version conflicts — Mitigation: Semantic versioning, compatibility checking
- Risk: Malicious skills — Mitigation: Validation, sandboxing

## Dependencies

- 06-001: MCP Tool Registry (skills may depend on MCP tools)

## Notes

- Skills should follow semantic versioning
- Consider adding skill categories for organization
- Skill compatibility should check both API and dependency compatibility
- Usage analytics should help identify popular and deprecated skills
