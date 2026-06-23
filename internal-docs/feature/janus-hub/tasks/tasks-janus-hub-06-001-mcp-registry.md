---
story_id: "06-001"
story_title: "MCP Tool Registry"
story_name: "mcp-registry"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 6
parallel_id: 1
branch: "feature/current/janus-hub/story-06-001-mcp-registry"
status: "todo"
assignee: ""
reviewer: ""
dependencies: ["01-002"]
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

Implement MCP tool registration and discovery system with resource metadata, documentation, search and querying, dependency tracking, resource lifecycle management, and access control.

## Sub-Tasks

- [ ] Define MCP tool schema (name, version, capabilities, metadata)
- [ ] Implement MCP tool registration API
- [ ] Add MCP tool discovery and listing
- [ ] Implement MCP tool metadata management
- [ ] Create MCP tool documentation storage
- [ ] Add MCP tool search and querying
- [ ] Implement MCP tool dependency tracking
- [ ] Add MCP tool versioning and deprecation
- [ ] Implement MCP tool access control
- [ ] Create MCP tool usage analytics
- [ ] Add MCP tool health monitoring
- [ ] Implement MCP tool proxy/forwarding
- [ ] Create MCP tool validation and testing
- [ ] Write unit tests for MCP registry operations
- [ ] Document MCP tool registration and usage

## Relevant Files

- `packages/core/src/registry/mcp/mod.rs` — MCP registry module
- `packages/core/src/registry/mcp/schema.rs` — MCP tool schema
- `packages/core/src/registry/mcp/registration.rs` — Tool registration
- `packages/core/src/registry/mcp/discovery.rs` — Tool discovery
- `packages/core/src/registry/mcp/metadata.rs` — Metadata management
- `packages/core/src/registry/mcp/search.rs` — Search and querying
- `packages/core/src/registry/mcp/versioning.rs` — Versioning
- `packages/core/src/registry/mcp/access.rs` — Access control
- `packages/core/src/registry/mcp/analytics.rs` — Usage analytics
- `packages/core/src/registry/mcp/proxy.rs` — Tool proxying
- `packages/core/Cargo.toml` — MCP registry dependencies
- `config/mcp.yaml` — MCP registry configuration

## Acceptance Criteria

- [ ] MCP tools registered with proper schema
- [ ] Discovery API lists available tools
- [ ] Metadata stored and retrieved correctly
- [ ] Search returns relevant tools
- [ ] Dependency tracking works
- [ ] Versioning supports multiple versions
- [ ] Access control enforced
- [ ] Usage analytics collected
- [ ] Health monitoring reports tool status
- [ ] Proxying forwards MCP requests
- [ ] Unit tests cover registry operations
- [ ] MCP registration documented

## Test Plan

- Unit: `cargo test --package core --lib registry::mcp`
- Integration: Test MCP tool registration and discovery
- Proxy: Test MCP tool proxying

## Observability

- MCP tool registration metrics
- Tool usage metrics
- Search performance metrics
- Proxy latency metrics

## Compliance

- MCP tool access control enforced
- Tool usage logged for audit
- Tool validation prevents malicious tools
- Tool deprecation documented

## Risks & Mitigations

- Risk: Malicious MCP tools — Mitigation: Validation, sandboxing
- Risk: Tool dependency conflicts — Mitigation: Dependency resolution, versioning

## Dependencies

- 01-002: Database Schema (MCP tool metadata stored in database)

## Notes

- MCP tools should follow Model Context Protocol specification
- Consider adding MCP tool categories for organization
- Tool proxying should support both local and remote MCP servers
- Usage analytics should help identify popular and unused tools
