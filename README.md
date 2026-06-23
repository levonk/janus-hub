# Janus-Hub

A Rust-based AI operations platform that acts as a multi-directional proxy and management layer for AI agents, inference providers, and task tracking.

## Overview

Named after the Roman god Janus who looks in both directions, Janus-Hub enables both upstream (calling other AI tools) and downstream (being called by other tools) integrations with pluggable architecture for AI agents, inference proxies, task trackers, and resource management.

## Features

- **Inference Proxy**: Protocol translation between OpenAI, Anthropic, and custom AI APIs with streaming support
- **Pluggable Architecture**: Plugin system for AI agents (Pi, Hermes, Omnigent, etc.)
- **Composable Harness Processing**: Harness wrappers with pluggable subroutines (CLI, AI interactions, conditional logic, looping)
- **Task Management**: Local markdown file organization with hierarchical tasks and subtasks
- **GraphQL API**: Comprehensive GraphQL API with streaming support and subscriptions
- **Pluggable Notifications**: Discord, Telegram, Slack notification plugins for human-in-the-loop
- **Resource Registry**: Central registry for MCP tools, skills, and knowledge management
- **Pluggable Authentication/Authorization**: None, local YAML, JWT, OAuth2, web, X-header standards
- **Pluggable Logging**: JSONC format logging with enhanced Claude Code format, SQLite backend
- **Human-in-the-Loop**: Approval workflows with pluggable notification systems
- **Basic Analytics**: Usage metrics and basic dashboard
- **AI Agent Event Processing**: Destination for AI agent coding hooks with async/sync event paths
- **Event Stub Deployment**: User-deployable event stubs with queue-based processing
- **Pluggable Event Handlers**: Custom event handling for AI agent lifecycle events
- **Interfaces**: TUI and GraphQL API-first, with Web UI planned

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                    Janus-Hub Platform                            │
├─────────────────────────────────────────────────────────────────┤
│  API Gateway & Proxy Layer (Axum + Tower)                        │
│  ├── Multi-Protocol Support (HTTP, WebSocket, SSE)                │
│  ├── GraphQL API with Subscriptions                               │
│  ├── Webhook Endpoint for AI Agent Events                         │
│  ├── Request/Response Transformation                              │
│  ├── Protocol Translation (OpenAI ↔ Anthropic ↔ Custom)          │
│  ├── Pluggable Endpoints                                         │
│  └── Context Injection & Extraction                               │
├─────────────────────────────────────────────────────────────────┤
│  AI Agent Event Processing Layer                                  │
│  ├── Event Ingestion (Webhooks)                                   │
│  ├── Event Validation & Schema Enforcement                        │
│  ├── Dual Processing Paths                                       │
│  │   ├── Async Path (Queue-based)                                │
│  │   └── Sync Path (Direct processing)                            │
│  ├── Event Stub Deployment                                        │
│  ├── Pluggable Event Handlers                                    │
│  ├── Event Queue Processing                                      │
│  └── Event Correlation & Tracing                                 │
├─────────────────────────────────────────────────────────────────┤
│  Composable Harness Processing Layer                              │
│  ├── Harness Wrappers & Composition                              │
│  ├── Harness Subroutines (CLI, AI, Human-in-the-Loop)           │
│  ├── Conditional Logic & Heuristics                              │
│  ├── Looping Constructs                                          │
│  └── State Management                                            │
├─────────────────────────────────────────────────────────────────┤
│  Task Orchestration Engine                                        │
│  ├── Local Markdown File Management                              │
│  ├── Hierarchical Task & Subtask Organization                    │
│  ├── GraphQL API for Task Operations                             │
│  ├── Dependency Resolution & Scheduling                           │
│  └── Task Lifecycle Management                                   │
├─────────────────────────────────────────────────────────────────┤
│  Resource Management Layer                                        │
│  ├── MCP Registry & Proxy                                         │
│  ├── Skills Registry & Versioning                                │
│  ├── Knowledge Management (Graph-RAG)                             │
│  └── Human-in-the-Loop Workflows                                  │
├─────────────────────────────────────────────────────────────────┤
│  Integration Layer (Bi-Directional)                               │
│  ├── Downstream Integrations (Pi, Omnigent, Claude Code, etc.)    │
│  ├── Upstream Integrations (Tools that call us)                   │
│  ├── Pluggable Protocol Translation                              │
│  └── Provider Abstraction (OpenAI, Anthropic, Custom)             │
├─────────────────────────────────────────────────────────────────┤
│  Pluggable Systems                                                │
│  ├── Authentication/Authorization Plugins                         │
│  ├── Notification Plugins (Discord, Telegram, Slack)              │
│  ├── Logging Plugins (JSONC, SQLite, Custom)                      │
│  ├── Governance Policy Plugins                                   │
│  └── Tool Calling & MCP Wrappers                                 │
├─────────────────────────────────────────────────────────────────┤
│  Data Layer                                                       │
│  ├── SQLite Database (Open Source)                                │
│  ├── File System (Markdown Tasks)                                 │
│  ├── Cache Layer (Redis)                                          │
│  └── Message Queue (RabbitMQ/Kafka)                              │
└─────────────────────────────────────────────────────────────────┘
```

## Project Structure

```
janus-hub/
├── apps/
│   ├── proxy/              # Rust inference proxy with GraphQL API
│   └── web/                # Next.js web interface (Phase 2)
├── packages/
│   ├── core/               # Shared core libraries
│   ├── plugin-interface/   # Plugin system interface
│   ├── harness-engine/     # Composable harness processing
│   ├── event-processor/   # AI agent event processing (async/sync)
│   ├── task-manager/       # Local markdown task management
│   ├── notification/        # Pluggable notification system
│   └── logging/            # Pluggable logging system
├── internal-docs/
│   ├── prd/                # Product requirements documents
│   └── adr/                # Architecture decision records
└── tasks/                  # Task tracking and implementation
```

## Development

### Prerequisites

- Devbox for environment management
- Rust toolchain
- Node.js and pnpm
- Docker for containerization
- RabbitMQ or Kafka for event processing (optional for local development)

### Setup

```bash
# Clone the repository
git clone https://github.com/levonk/janus-hub.git
cd janus-hub

# Start devbox environment
devbox shell

# Install dependencies
pnpm install

# Build all projects
nx run-many -t build

# Run development servers
nx run proxy:dev
nx run web:dev  # Phase 2
```

### Testing

```bash
# Run all tests
nx run-many -t test

# Run specific project tests
nx test proxy
nx test core
```

## Roadmap

### Phase 1: Foundation (MVP)
- Core inference proxy with protocol translation and streaming
- Local markdown task management with GraphQL API
- Composable harness processing framework
- Pluggable notification system (Discord/Telegram/Slack)
- AI agent event processing with async/sync paths
- Event stub deployment system
- Pi and Hermes agent integrations as plugins
- TUI interface

### Phase 2: Core Platform
- Resource registry (MCP tools, skills)
- Human-in-the-loop approval workflows
- GraphQL API completion with subscriptions
- Pluggable authentication/authorization system
- Pluggable logging system with JSONC format
- Advanced event handler composition

### Phase 3: Enhanced Features
- Advanced harness composition features
- Governance policies framework
- Tool calling wrappers and MCP wrappers
- Logging plugins and enhanced monitoring
- Event processing optimization and monitoring
- Web UI development (Next.js)

### Phase 4: Ecosystem
- Meta-harness generation
- Knowledge management (Graph-RAG)
- Plugin ecosystem development
- Community and documentation

## Enterprise Edition

An enterprise edition with multi-tenancy, PostgreSQL database, advanced security, and comprehensive analytics is planned as a separate commercial offering. See the enterprise tracker for details:

**Enterprise Tracker**: `/Users/micro/Documents/2ndbrain/2ndbrain/Work/01 OandO/Business Ideas/Candidate Businesses/Me Too Ideas/AI Analytics Platform/janus-hub-enterprise-tracker.md`

### Enterprise Features
- Multi-tenancy with PostgreSQL
- SSO and LDAP integration
- Advanced security and compliance
- Comprehensive analytics dashboards
- Enterprise support and SLAs

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for contribution guidelines.

## License

See [LICENSE.md](LICENSE.md) for license information.

## Acknowledgments

- Built on architectural patterns from the AI Dashboard pipeline
- Inspired by Pi's development philosophy (composable, proxy-first)
- Uses Levonk Base Boilerplate for project scaffolding

## Security Philosophy

Janus-Hub is built around responsible security and trust:

- **Security First**: Fundamental authentication building blocks (JWT, bcrypt, OAuth2) are in the open source version to establish trust and enable responsible deployment
- **Enterprise Extensions**: Enterprise-specific authentication (SSO, LDAP, RADIUS) builds on the solid open source foundation
- **Pluggable Architecture**: All authentication methods are pluggable, allowing customization without compromising security
- **Transparent Security**: Open source security components enable audit and verification by the community