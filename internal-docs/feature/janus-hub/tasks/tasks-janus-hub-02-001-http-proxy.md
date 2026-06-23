---
story_id: "02-001"
story_title: "HTTP Proxy Server with Axum"
story_name: "http-proxy"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 2
parallel_id: 1
branch: "feature/current/janus-hub/story-02-001-http-proxy"
status: "todo"
assignee: ""
reviewer: ""
dependencies: ["01-001", "01-004"]
parallel_safe: true
modules: ["apps/proxy"]
priority: "MUST"
risk_level: "medium"
tags: ["feat", "backend", "proxy"]
due: "2026-07-08"
created_at: "2026-06-22"
updated_at: "2026-06-22"
---

## Summary

Implement the core HTTP proxy server using Axum framework with request/response interception, health check endpoint, metrics endpoint, and integration with the logging system. This provides the foundation for the inference proxy functionality.

## Sub-Tasks

- [ ] Set up Axum web server with Tokio runtime
- [ ] Implement HTTP request interception middleware
- [ ] Implement HTTP response interception middleware
- [ ] Create health check endpoint (GET /health)
- [ ] Create metrics endpoint (GET /metrics) with Prometheus format
- [ ] Implement request/response body transformation hooks
- [ ] Add standard HTTP method support (GET, POST, PUT, DELETE, PATCH)
- [ ] Integrate with logging system for request/response logging
- [ ] Add request ID generation and context propagation
- [ ] Implement basic error handling and error responses
- [ ] Add CORS support configuration
- [ ] Implement request timeout handling
- [ ] Add proxy configuration (upstream endpoints, routing rules)
- [ ] Create proxy server startup and shutdown logic
- [ ] Write integration tests for proxy endpoints
- [ ] Document proxy configuration and deployment

## Relevant Files

- `apps/proxy/src/main.rs` — Proxy server entry point
- `apps/proxy/src/server.rs` — Axum server setup
- `apps/proxy/src/middleware/request_intercept.rs` — Request interception
- `apps/proxy/src/middleware/response_intercept.rs` — Response interception
- `apps/proxy/src/handlers/health.rs` — Health check handler
- `apps/proxy/src/handlers/metrics.rs` — Metrics handler
- `apps/proxy/src/config.rs` — Proxy configuration
- `apps/proxy/src/context.rs` — Request context management
- `apps/proxy/Cargo.toml` — Axum and Tokio dependencies
- `config/proxy.yaml` — Proxy configuration file

## Acceptance Criteria

- [ ] Axum server starts and listens on configured port
- [ ] Health check endpoint returns 200 OK with service status
- [ ] Metrics endpoint returns Prometheus-formatted metrics
- [ ] Request interception middleware captures request data
- [ ] Response interception middleware captures response data
- [ ] All standard HTTP methods supported
- [ ] Logging system captures request/response data
- [ ] Request IDs generated and propagated
- [ ] Error handling returns appropriate HTTP status codes
- [ ] Integration tests verify proxy functionality
- [ ] Configuration documentation complete

## Test Plan

- Unit: `cargo test --package proxy`
- Integration: Test proxy with actual HTTP requests
- Health: `curl http://localhost:port/health`
- Metrics: `curl http://localhost:port/metrics`

## Observability

- Request/response logging
- Request latency metrics
- Error rate tracking
- Connection pool metrics

## Compliance

- Request logging excludes sensitive data (PII)
- Error responses don't leak internal details
- Security headers documented

## Risks & Mitigations

- Risk: Proxy becomes bottleneck — Mitigation: Implement connection pooling, async processing
- Risk: Memory leaks from request buffering — Mitigation: Use streaming, limit buffer sizes

## Dependencies

- 01-001: Project setup (monorepo structure)
- 01-004: Logging system (request/response logging)

## Notes

- Use Axum middleware for interception logic
- Consider adding rate limiting middleware
- Metrics should include request counts, latency, error rates
- Configuration should support multiple upstream endpoints
