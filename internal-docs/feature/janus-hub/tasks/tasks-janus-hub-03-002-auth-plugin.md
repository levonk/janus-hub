---
story_id: "03-002"
story_title: "Authentication Plugin System"
story_name: "auth-plugin"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 3
parallel_id: 2
branch: "feature/current/janus-hub/story-03-002-auth-plugin"
status: "in-progress"
assignee: ""
reviewer: ""
dependencies: ["01-003"]
parallel_safe: true
modules: ["packages/core"]
priority: "MUST"
risk_level: "high"
tags: ["feat", "backend", "security"]
due: "2026-07-15"
created_at: "2026-06-22"
updated_at: "2026-06-22"
---

## Summary

Implement pluggable authentication system supporting multiple authentication methods: None, local YAML, JWT, OAuth2/OIDC, web-based, X-header standards, and API keys. Integrate with plugin interface for extensibility.

## Sub-Tasks

- [x] Define authentication trait with authenticate method
- [x] Implement None authentication (no-op auth)
- [x] Implement local YAML file authentication
- [x] Implement JWT token authentication (sign, verify, refresh)
- [x] Implement OAuth2/OIDC plugin interface
- [x] Implement web-based authentication interface
- [x] Implement X-header standards authentication
- [x] Implement API key authentication
- [x] Add password hashing with bcrypt
- [x] Implement token management and validation
- [x] Add session management
- [x] Create authentication plugin registry
- [x] Implement authentication middleware for Axum
- [x] Add authentication configuration (YAML-based)
- [x] Write unit tests for authentication methods
- [ ] Document authentication configuration and usage

## Relevant Files

- `packages/core/src/auth/mod.rs` — Authentication module
- `packages/core/src/auth/trait.rs` — Authentication trait
- `packages/core/src/auth/none.rs` — None authentication
- `packages/core/src/auth/yaml.rs` — YAML file authentication
- `packages/core/src/auth/jwt.rs` — JWT authentication
- `packages/core/src/auth/oauth2.rs` — OAuth2/OIDC interface
- `packages/core/src/auth/web.rs` — Web-based authentication
- `packages/core/src/auth/headers.rs` — X-header authentication
- `packages/core/src/auth/api_key.rs` — API key authentication
- `packages/core/src/auth/session.rs` — Session management
- `packages/core/src/auth/middleware.rs` — Axum authentication middleware
- `packages/core/src/auth/config.rs` — Authentication configuration
- `packages/core/Cargo.toml` — Authentication dependencies
- `config/auth.yaml` — Authentication configuration
- `config/users.yaml` — Local user database

## Acceptance Criteria

- [x] Authentication trait defines required methods
- [x] None authentication allows unauthenticated access
- [x] YAML authentication validates against local users
- [x] JWT authentication signs and verifies tokens correctly
- [x] OAuth2/OIDC interface supports standard flows
- [x] Web-based authentication interface is functional
- [x] X-header authentication validates headers
- [x] API key authentication validates keys
- [x] Password hashing uses bcrypt with proper work factor
- [x] Token management handles creation, validation, refresh
- [x] Session management tracks active sessions
- [x] Authentication middleware integrates with Axum
- [x] Unit tests cover authentication methods
- [x] Authentication documentation complete

## Test Plan

- Unit: `cargo test --package core --lib auth`
- Integration: Test authentication middleware with proxy
- Security: Test JWT token validation and expiration

## Observability

- Authentication success/failure metrics
- Token issuance and validation metrics
- Session lifecycle metrics
- Authentication method usage metrics

## Compliance

- Password hashing follows security best practices
- JWT tokens have proper expiration
- Session timeout policies enforced
- Authentication failures logged for audit

## Risks & Mitigations

- Risk: Weak authentication methods — Mitigation: Use bcrypt, proper JWT validation
- Risk: Token leakage — Mitigation: Short token lifetimes, secure storage

## Dependencies

- 01-003: Plugin Interface (authentication plugins use plugin system)

## Notes

- JWT should use RS256 for production, HS256 for development
- OAuth2 should support common providers (Google, GitHub, etc.)
- X-header auth is useful for service-to-service authentication
- Session management should support cleanup of expired sessions
