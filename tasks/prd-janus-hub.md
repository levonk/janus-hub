# Product Requirements Document (PRD)

## Introduction / Overview
- **Feature name:** Janus-Hub
- **Summary:** A Rust-based AI operations platform that acts as a multi-directional proxy and management layer for AI agents, inference providers, and task tracking. Named after the Roman god Janus who looks in both directions, Janus-Hub enables both upstream (calling other AI tools) and downstream (being called by other tools) integrations with pluggable architecture for AI agents, inference proxies, task trackers, and resource management.
- **Context:**
  - This platform addresses the gap in the AI ecosystem for AI operations management
  - It provides a unified layer for managing AI agents, inference calls, task tracking, and resource registries
  - Integrates with existing AI tools (Pi, Omnigent, Hermes, Claude Code, Codex) as pluggable components
  - Can act as an inference proxy for tools it doesn't natively support, with protocol translation
  - Self-hosted single-tenant deployment for open source version
  - Enterprise version with multi-tenancy available separately

## Goals
- Provide a flexible, pluggable architecture for AI operations management
- Enable multi-directional integration with AI tools (upstream and downstream)
- Support protocol translation between different AI APIs (OpenAI, Anthropic, custom)
- Centralize task management with local markdown file organization
- Provide a unified resource registry for MCP tools, skills, and knowledge management
- Enable human-in-the-loop workflows with pluggable notification systems
- Support composable harness processing with pluggable subroutines
- Provide GraphQL API with streaming support
- Support pluggable authentication/authorization
- Act as a destination for AI agent coding hooks with async/sync event paths
- Enable users to deploy event stubs that queue events for pluggable handling
- Provide TUI and API-first interfaces, with Web UI as secondary concern

## User Stories

### Platform Administrator
- As a platform administrator, I want to create harness wrappers so that I can customize how AI agents interact with the platform.
- As a platform administrator, I want to create tool calling wrappers so that I can customize how tools are invoked.
- As a platform administrator, I want to create MCP wrappers so that I can integrate MCP servers with custom logic.
- As a platform administrator, I want to create logging plugins so that I can customize how operations are logged.
- As a platform administrator, I want to create governance policies so that I can enforce rules on AI operations.
- As a platform administrator, I want to configure AI agent integrations as plugins so that I can add/remove AI tools without modifying core code.
- As a platform administrator, I want to set up protocol translation rules so that I can use different AI providers through a unified interface.
- As a platform administrator, I want to monitor AI operations metrics so that I can understand usage patterns and optimize performance.

### Developer
- As a developer, I want to use Janus-Hub as an inference proxy so that I can route AI calls through a central management layer.
- As a developer, I want to use GraphQL API so that I can query exactly the data I need efficiently.
- As a developer, I want streaming API support so that I can handle real-time AI responses.
- As a developer, I want clear API documentation so that I can understand how to integrate with the platform.
- As a developer, I want both TUI and GraphQL interfaces so that I can interact with the platform programmatically or via terminal.
- As a developer, I want to create composable harnesses with subroutines so that I can build complex AI workflows.

### AI Agent User
- As an AI agent user, I want to track my AI interactions as local markdown files so that I have a complete audit trail in a human-readable format.
- As an AI agent user, I want to use different AI providers through a single interface so that I can switch providers without changing my code.
- As an AI agent user, I want to access a central resource registry so that I can discover and use MCP tools and skills across projects.
- As an AI agent user, I want to receive notifications via Discord/Telegram/Slack so that I can stay informed of important events.

### AI Agent Developer
- As an AI agent developer, I want to send coding hook events to Janus-Hub so that I can trigger custom workflows based on agent lifecycle events.
- As an AI agent developer, I want to deploy event stubs so that I can customize event handling without modifying core code.
- As an AI agent developer, I want to choose between async and sync event processing so that I can optimize for performance or immediate response.
- As an AI agent developer, I want to monitor event processing metrics so that I can understand event handling performance and reliability.

### Compliance Officer
- As a compliance officer, I want to audit AI operations so that I can verify regulatory compliance and data governance.
- As a compliance officer, I want to see AI usage statistics so that I can measure adoption and effectiveness.
- As a compliance officer, I want to configure approval workflows so that sensitive AI operations require human review.

## Functional Requirements

### Core Inference Proxy
MUST provide HTTP proxy interface for AI inference:
- Accept HTTP requests with AI inference payloads (OpenAI, Anthropic, custom formats)
- Intercept request/response bodies for transformation and logging
- Support protocol translation between OpenAI and Anthropic APIs
- Forward transformed requests to upstream AI providers
- Return transformed responses to downstream services
- Support standard HTTP methods (GET, POST, PUT, DELETE, PATCH)
- Support streaming responses for real-time AI interactions (SSE, WebSocket)
- Provide health check endpoint: `GET /health`
- Provide metrics endpoint: `GET /metrics`

MUST support protocol translation:
- OpenAI ↔ Anthropic request/response format translation
- Custom protocol translation plugins
- Pluggable endpoint configuration
- Model name mapping between providers
- Response format normalization

### Pluggable AI Agent Integration
MUST support plugin architecture for AI agents:
- Pi agent integration (downstream integration)
- Hermes agent integration (downstream integration)
- Omnigent integration (agent orchestration)
- Generic OpenAI/Anthropic proxy (inference proxy)
- Plugin discovery and registration system
- Hot-reload of plugin configurations
- Plugin health monitoring and isolation

MUST provide integration framework:
- Abstract interface for AI agent plugins
- Plugin lifecycle management (load, initialize, shutdown)
- Plugin configuration management
- Plugin communication protocols (HTTP, WebSocket, gRPC)
- Plugin dependency resolution

### Composable Harness Processing
MUST support composable harness architecture:
- Harness wrappers that can wrap other harnesses
- Harness subroutines with individual control flow
- Support for human-in-the-loop checkpoints in subroutines
- CLI execution capabilities in subroutines
- AI interaction capabilities in subroutines
- Conditional logic for AI decisions
- Heuristical and fuzzy logic support
- Looping constructs in harness subroutines
- Harness composition and nesting

MUST provide harness processing framework:
- Abstract harness interface
- Subroutine execution engine
- State management across harness execution
- Error handling and recovery
- Performance monitoring

### Task Management System
MUST support local markdown file task management:
- Task creation as markdown files with frontmatter
- Hierarchical task organization with parent-child relationships
- Subtask support within task files
- Task status management (pending, in_progress, review, completed, blocked)
- Task tagging and categorization in frontmatter
- Task dependencies and scheduling
- Task assignment and ownership
- Markdown-based task editing and viewing

MUST provide task tracking via GraphQL:
- GraphQL API for task CRUD operations
- Task query and filtering
- Task history and audit trail
- Task metrics and reporting
- Real-time task updates via GraphQL subscriptions

### Pluggable Notification System
MUST support notification plugins:
- Discord notification integration
- Telegram notification integration
- Slack notification integration
- Custom notification plugin interface
- Notification routing and filtering
- Notification templates and formatting
- Notification retry and failure handling

MUST provide notification framework:
- Abstract notification interface
- Plugin lifecycle management
- Notification queue management
- Notification history and tracking

### Resource Registry
MUST provide central resource registry:
- MCP tool registration and discovery
- Skills registry with versioning
- Knowledge management integration (Graph-RAG)
- Resource metadata and documentation
- Resource search and querying
- Resource dependency tracking

MUST support resource lifecycle:
- Resource registration and validation
- Resource versioning and deprecation
- Resource access control
- Resource usage analytics

### Human-in-the-Loop Workflows
MUST support approval workflows:
- Approval request creation for sensitive operations
- Approval assignment and routing
- Approval decision tracking
- Pluggable notification system for approvals
- Approval audit trail

MUST provide workflow configuration:
- Workflow definition and rules
- Conditional approval logic
- Escalation paths
- Timeout handling

### GraphQL API
MUST provide GraphQL API:
- Comprehensive GraphQL schema for all platform features
- GraphQL API documentation (GraphQL Playground, introspection)
- GraphQL authentication and authorization
- GraphQL rate limiting
- Real-time updates via GraphQL subscriptions
- Streaming support for AI responses

MUST support GraphQL features:
- Query and mutation operations
- Subscription operations for real-time updates
- Schema stitching for plugin extensions
- Custom scalar types
- Directive support for authorization

### Pluggable Authentication/Authorization
MUST support authentication plugins:
- None (no authentication)
- Local YAML file authentication
- JWT token authentication
- OAuth2/OIDC plugin support
- Web-based authentication
- X-header standards authentication (header-based auth)
- API key authentication plugin
- Token management and validation
- Session management
- Password hashing with bcrypt

MUST support authorization plugins:
- Basic role-based access control (RBAC)
- Permission management
- Custom authorization plugin interface (enterprise version)
- Policy evaluation engine (enterprise version)

### Pluggable Logging System
MUST support JSONC format logging:
- Enhanced Claude Code logging format
- Structured logging with JSONC
- Pluggable logging backends
- Local file logging backend
- SQLite database logging backend
- Custom logging backend interface

MUST provide logging framework:
- Abstract logging interface
- Log level management
- Log rotation and retention
- Log aggregation support
- Performance logging
- Error tracking

### AI Agent Event Processing
MUST support event ingestion from AI agent coding hooks:
- HTTP webhook endpoint for AI agent events
- Event validation and schema enforcement
- Event routing based on event type and source
- Support for Claude Code hooks (pre-tool-use, post-tool-use, session-start, session-end, etc.)
- Support for Codex hooks and other AI agent hooks
- Event deduplication and idempotency

MUST support dual event processing paths:
- **Async Event Path**: Queue-based processing for non-blocking event handling
- **Sync Event Path**: Direct processing for immediate response requirements
- Configurable path selection per event type
- Fallback from sync to async on processing failures
- Event priority and ordering guarantees

MUST support event stub deployment:
- User-deployable event stub functions
- Stub registration and versioning
- Stub validation and sandboxing
- Hot-reload of event stubs
- Stub dependency management
- Stub health monitoring

MUST provide event queue processing:
- Message queue integration (RabbitMQ/Kafka)
- Event queue management and monitoring
- Parallel event processing with worker pools
- Event retry and failure handling
- Dead letter queue for failed events
- Event processing metrics and monitoring

MUST support pluggable event handlers:
- Abstract event handler interface
- Handler lifecycle management (load, initialize, shutdown)
- Handler chaining and composition
- Conditional handler execution
- Handler error handling and recovery
- Handler performance monitoring

MUST provide event processing framework:
- Event schema validation and transformation
- Event enrichment and context injection
- Event aggregation and batching
- Event correlation and tracing
- Event archive and retention policies

### User Interfaces
MUST provide TUI (Terminal User Interface):
- Interactive terminal interface for platform management
- Real-time monitoring and logs
- Task management via terminal
- Plugin management via terminal
- Harness composition and editing

MAY provide Web UI (Phase 2):
- Next.js-based web interface
- Real-time dashboard and monitoring
- Task management via web
- Plugin management via web
- GraphQL playground integration

## Non-Functional Requirements

### Performance
- Inference proxy latency: Target <50ms for typical requests (protocol translation overhead)
- End-to-end task creation: Target <100ms for typical operations
- GraphQL query latency: Target <200ms for typical queries
- Throughput: Support 1000+ concurrent requests
- Memory usage: <4GB for typical workloads
- Plugin isolation: Plugin failures must not crash core platform
- Streaming latency: Target <100ms for streaming responses

### Security
- MUST run as non-root user in container
- MUST support TLS/HTTPS for secure communication
- MUST not log raw sensitive data (only metadata and metrics)
- MUST support secure configuration file handling
- MUST validate all configuration inputs
- MUST implement authentication and authorization for API access
- MUST implement plugin sandboxing and isolation
- MUST support secure credential management

### Reliability
- MUST handle plugin failures gracefully
- MUST provide fallback behavior on integration errors
- MUST log all operations for audit trail
- MUST support graceful degradation
- MUST provide health checks for all components
- MUST support configuration hot-reload without service restart
- MUST support notification system reliability

### Scalability
- MUST support horizontal scaling for proxy layer
- MUST support distributed task processing
- MUST support plugin scaling
- MUST support database connection pooling
- MUST support caching for frequently accessed resources

### Observability
- MUST provide structured logging (JSONC format)
- MUST provide metrics collection (Prometheus format)
- MUST provide distributed tracing (OpenTelemetry)
- MUST provide health check endpoints
- MUST provide performance monitoring
- MUST support enhanced Claude Code logging format
- MUST provide basic analytics dashboard
- MUST provide usage metrics and reporting

## Technical Considerations

### Architecture
- **Core Platform**: Rust-based proxy and management layer
- **Plugin System**: WASM-based or process-based plugin isolation
- **Database**: SQLite for local deployment (open source version)
- **Message Queue**: RabbitMQ or Kafka for async event processing
- **Cache**: Redis for caching and session management
- **Vector DB**: Qdrant or Weaviate for knowledge management (Graph-RAG)
- **Graph DB**: Neo4j or NebulaGraph for knowledge graph

### Tech Stack
- **Backend**: Rust with Axum framework
- **Async Runtime**: Tokio
- **Database**: SQLx for SQLite, SeaORM for ORM
- **Message Queue**: RabbitMQ or Kafka for async event processing
- **GraphQL**: async-graphql or juniper
- **Authentication**: JWT with plugin support
- **TUI**: Ratatui or Crossterm
- **Web UI**: Next.js with TypeScript (Phase 2)
- **Build System**: Nx monorepo with pnpm workspaces
- **Containerization**: Docker with multi-stage builds
- **Streaming**: SSE and WebSocket support

### Plugin Architecture
- **Plugin Interface**: Well-defined Rust trait for plugins
- **Plugin Discovery**: Dynamic loading from configured directories
- **Plugin Communication**: gRPC or HTTP for plugin communication
- **Plugin Isolation**: Process-based or WASM-based isolation
- **Plugin Configuration**: YAML/JSON configuration per plugin

### Harness Composition
- **Harness Interface**: Abstract trait for harness implementations
- **Subroutine Engine**: Execution engine for harness subroutines
- **State Management**: State persistence across harness execution
- **Composition Rules**: Rules for valid harness composition
- **Validation**: Harness validation before execution

## Success Metrics
- **Adoption**: Number of active users and projects
- **Integration Coverage**: Number of supported AI agent integrations
- **Performance**: Proxy latency <50ms for 95th percentile
- **Reliability**: 99.9% uptime for core platform
- **Plugin Ecosystem**: Number of community plugins
- **Task Tracking**: Number of tasks tracked in markdown files
- **Resource Registry**: Number of registered resources (MCP tools, skills)
- **Harness Compositions**: Number of composed harnesses created

## Open Questions
- **Plugin Isolation**: Should we use WASM or process-based isolation for plugins?
- **Database Schema**: Detailed schema design for local SQLite task management?
- **GraphQL Schema**: Detailed GraphQL schema design for all features?
- **Harness Composition**: Specific rules and validation for harness composition?
- **Notification Plugins**: Additional notification platforms beyond Discord/Telegram/Slack?
- **Web UI Timeline**: When should Web UI development begin relative to TUI and GraphQL API?

## Dependencies
- **Privacy Orchestrator**: Potential plugin integration for PII transformation
- **Levonk Base Boilerplate**: Use for project scaffolding (Rust CLI, Next.js web)
- **Devbox**: Development environment management
- **Nx Monorepo**: Build system and orchestration

## Timeline / Milestones

### Phase 1: Foundation (MVP)
- **Week 1-2**: Project setup, core architecture, plugin framework
- **Week 3-4**: Inference proxy with OpenAI/Anthropic protocol translation
- **Week 5-6**: Local markdown task management with GraphQL API
- **Week 7-8**: Composable harness processing framework
- **Week 9-10**: Pi and Hermes agent integrations as plugins
- **Week 11-12**: Pluggable notification system (Discord/Telegram/Slack)
- **Week 13-14**: Testing, documentation, initial release

### Phase 2: Core Platform
- **Week 15-16**: Resource registry (MCP tools, skills)
- **Week 17-18**: Human-in-the-loop approval workflows
- **Week 19-20**: GraphQL API completion and documentation
- **Week 21-22**: Pluggable authentication/authorization system
- **Week 23-24**: Pluggable logging system with JSONC format
- **Week 25-26**: Performance optimization and testing

### Phase 3: Enhanced Features
- **Week 27-28**: Advanced harness composition features
- **Week 29-30**: Governance policies framework
- **Week 31-32**: Tool calling wrappers and MCP wrappers
- **Week 33-34**: Logging plugins and enhanced monitoring
- **Week 35-36**: Web UI development (Next.js)

### Phase 4: Ecosystem
- **Week 37-38**: Meta-harness generation
- **Week 39-40**: Knowledge management (Graph-RAG)
- **Week 41-42**: Plugin ecosystem development
- **Week 43-44**: Community and documentation

---
*Generated from PRD template*