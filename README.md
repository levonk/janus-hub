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
- **Pluggable Memory System**: Arena/proxy/rerank/merge/distill memory plugin that can be any backend (agentmemory, Honcho, Karpathy LLM Wiki, MemPalace, mem0) proxying hooks & MCP — see [Pluggable Memory System](#pluggable-memory-system)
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
│  ├── Pluggable Memory System (Arena/Proxy/Rerank/Merge/Distill)  │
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

## Pluggable Memory System

Janus-Hub's memory layer is a **pluggable proxy** that sits between AI agents and one or more memory backends. It can operate in five modes — arena, proxy, rerank, merge, and distill — and can proxy both **MCP tools** and **agent lifecycle hooks** to any configured backend.

### Memory Backends

The plugin abstracts over heterogeneous memory systems. Each backend implements a common interface (write, search, retrieve) while retaining its native strengths:

| Backend | Type | Strength | Storage |
|---|---|---|---|
| [agentmemory](https://github.com/rohitg00/agentmemory) | Memory engine + MCP | Hybrid search (BM25+vector+graph), auto-capture hooks, $0 cost | SQLite |
| [Honcho](https://github.com/plastic-labs/honcho) | Reasoning-first server | Peer model, dialectic reasoning, conclusions, perspective | PostgreSQL + pgvector |
| [Karpathy LLM Wiki](https://github.com/harrylabsj/llm-wiki-karpathy-plugin) | File-based wiki compiler | Obsidian-native, compounding synthesis, human-readable | File system (markdown) |
| [MemPalace](https://github.com/MemPalace/mempalace) | Verbatim memory + temporal KG | Local-first verbatim storage, bi-temporal knowledge graph, 96.6% R@5, auto-save hooks | SQLite + ChromaDB (pluggable to Qdrant/pgvector) |
| [mem0](https://github.com/mem0ai/mem0) | Universal memory layer | Multi-signal retrieval (semantic+BM25+entity+temporal), entity linking, managed cloud (SOC 2/HIPAA), 20+ framework integrations, 10M-token scale | Qdrant (default) + 20+ vector stores + SQL DB |

### Operating Modes

| Mode | What it does | When to use |
|---|---|---|
| **Proxy** | Routes requests to a single configured backend | Default — one backend, transparent passthrough |
| **Arena** | Fans out to all configured backends, returns results side-by-side with source tags | A/B comparison — see which backend wins per query |
| **Rerank** | Fans out, fuses with RRF, reranks top-K with BGE/LLM reranker | Best-of-all-worlds retrieval — merged + reranked results |
| **Merge** | Fans out, normalizes schemas, fuses with RRF, returns unified result set | Single answer from multiple backends without reranking |
| **Distill** | Logs arena/rerank winners per query, replicates winning memories to all backends | Convergence — over time both stores learn from each other |

### Hook & MCP Proxying

The plugin proxies two integration surfaces to backends:

**MCP tool proxying**: The plugin exposes a unified MCP tool surface (`memory_search`, `memory_save`, `memory_context`) to agents. Internally, it routes to the backend's native MCP tools (`memory_smart_search` for agentmemory, `honcho_search` for Honcho, `kb_search` for Karpathy Wiki, `mempalace_search` for MemPalace, `mem0_search` for mem0). In arena/rerank/merge mode, it fans out to all backends and fuses results.

**Hook proxying**: The plugin intercepts agent lifecycle hooks (pre-tool-use, post-tool-use, session-start, session-end, pre-compact) and forwards them to backends that support hooks. agentmemory has 12 native hooks; MemPalace has auto-save hooks for Claude Code, Codex CLI, and Cursor IDE; mem0 has lifecycle hooks for Claude Code, Cursor, and Codex; Honcho and Karpathy Wiki receive hook events via the plugin's adapter layer, which translates hook events into the backend's native write API.

```
┌──────────────────────────────────────────────────────┐
│                   AI Agent                            │
│  (Claude Code, Hermes, Codex, Cursor, etc.)          │
└──────────────────┬───────────────────────────────────┘
                   │ MCP tools + lifecycle hooks
┌──────────────────▼───────────────────────────────────┐
│           Janus-Hub Memory Plugin                     │
│                                                       │
│  Mode: proxy | arena | rerank | merge | distill      │
│                                                       │
│  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐ │
│  │ MCP     │  │ Hook    │  │ RRF     │  │ BGE     │ │
│  │ Proxy   │  │ Proxy   │  │ Fusion  │  │ Rerank  │ │
│  └────┬────┘  └────┬────┘  └────┬────┘  └────┬────┘ │
│       │            │            │            │       │
│       └────────────┴────────────┴────────────┘       │
│                    │                                  │
│         ┌──────────┼──────────┐                       │
│         │          │          │                       │
└─────────┼──────────┼──────────┼──────────────────────┘
          │          │          │
   ┌──────▼──┐  ┌────▼───┐  ┌──▼──────────┐  ┌──────────┐
   │agentmem │  │ Honcho │  │ Karpathy    │  │MemPalace │
   │:3111    │  │:8000   │  │ Wiki (files)│  │(stdio)   │
   │SQLite   │  │Postgres│  │ Markdown    │  │SQLite+   │
   │+graph   │  │+pgvec  │  │ +index.md   │  │ChromaDB  │
   └─────────┘  └────────┘  └─────────────┘  │+temp KG  │
                                               └──────────┘
          │
   ┌──────▼──────┐
   │   mem0      │
   │:8080/cloud  │
   │Qdrant + SQL │
   │+entity link │
   └─────────────┘
```

### Configuration

```yaml
memory:
  mode: rerank              # proxy | arena | rerank | merge | distill
  backends:
    - name: agentmemory
      type: agentmemory
      url: http://localhost:3111
      secret: ${AGENTMEMORY_SECRET}
    - name: honcho
      type: honcho
      url: http://localhost:8000
      workspace: my-workspace
      token: ${HONCHO_TOKEN}
    - name: karpathy-wiki
      type: karpathy-wiki
      vault_root: ~/vault
    - name: mempalace
      type: mempalace
      data_dir: ~/.mempalace        # local SQLite + ChromaDB
      # No URL — MemPalace runs as MCP stdio / CLI subprocess, not HTTP
      # For remote: run MemPalace on the remote machine and SSH in, or use Docker
    - name: mem0
      type: mem0
      url: https://app.mem0.ai      # managed cloud (SOC 2/HIPAA) or self-hosted http://localhost:8080
      api_key: ${MEM0_API_KEY}      # managed cloud key, or ADMIN_API_KEY for self-hosted
      # user_id / agent_id / app_id / run_id scoping set per-query, not in config
  rerank:
    method: bge             # bge | llm | none
    model: bge-reranker-v2-m3
    ollama_url: http://localhost:11434
    top_k: 10
  rrf:
    k: 60                   # standard RRF constant
  distill:
    log_path: ~/.janus-hub/memory-distill.jsonl
    replicate_on_win: true   # write winner to all backends
  hooks:
    proxy: true              # forward lifecycle hooks to backends
    inject_context: true     # prefetch + inject before LLM calls
```

### Distill Loop

In distill mode, the plugin logs which backend won each query (highest fused score, or human-judged via HITL approval). For queries where one backend won, the plugin replicates the winning memory to all other backends via their native write APIs. Over time, all backends converge on the same knowledge, but each retains its native structure (agentmemory keeps its graph, Honcho keeps its peer representations, Karpathy Wiki keeps its markdown pages, MemPalace keeps its verbatim text + temporal KG, mem0 keeps its LLM-extracted facts + entity links).

### Design Notes

- The plugin is a **Janus-Hub plugin** (implements the plugin interface from `packages/plugin-interface`), not a separate service. It runs inside the Janus-Hub proxy process.
- In **proxy mode** with a single backend, overhead is negligible — one extra HTTP hop.
- In **arena/rerank/merge mode**, latency is max(backend_latencies) + fusion overhead. Backends are queried in parallel.
- The plugin integrates with the existing **MCP Registry & Proxy** (story 06-001) and **Knowledge Management (Graph-RAG)** (Phase 4) layers.
- Hook proxying integrates with the existing **AI Agent Event Processing Layer** — hook events arrive via webhooks and are forwarded to backends via the plugin's adapter layer.

### Remote Backend Deployment

All five backends can run on a different machine from Janus-Hub and the agents. This enables a centralised memory server serving multiple agents across multiple machines.

| Backend | Remote-ready | Protocol | Auth | TLS |
|---|---|---|---|---|
| agentmemory | ⭐ Yes (HTTP only, built-in guards) | HTTP REST (:3111) | Bearer token (`AGENTMEMORY_SECRET`) | `AGENTMEMORY_REQUIRE_HTTPS=1` refuses plaintext to non-loopback |
| Honcho | ⭐ Yes (managed service proves it) | HTTP REST (:8000) | Bearer token (`HONCHO_TOKEN`) | Reverse proxy (Caddy/Nginx) or managed service |
| Karpathy Wiki | ☑️ Yes, with file sync | File system (local or mounted) | Filesystem permissions | SSH (git/SSHFS) or Syncthing TLS |
| MemPalace | ☑️ Yes, but local-first (MCP stdio) | MCP stdio + CLI + Python API (no HTTP server) | Filesystem permissions | SSH (if running on remote machine) |
| mem0 | ⭐ Yes (managed cloud is the default) | HTTP REST + MCP HTTP (`mcp.mem0.ai`) | API key (`MEM0_API_KEY`) or JWT | ⭐ Managed cloud HTTPS by default; reverse proxy for self-hosted |

**agentmemory, Honcho, and mem0** are HTTP-only — no filesystem access, no IPC, no shared state. Set the URL to the remote server and all hooks, MCP tools, and SDK calls work identically. agentmemory's Hermes plugin has explicit remote-host detection: it warns on plaintext HTTP with a bearer token to non-loopback hosts, and `AGENTMEMORY_REQUIRE_HTTPS=1` hard-refuses it. Honcho's managed service at `api.honcho.dev` is literally a remote Honcho instance. mem0's managed cloud at `app.mem0.ai` is the default deployment — SOC 2/HIPAA compliant, automatic scaling, audit logs.

**Karpathy Wiki** is file-based, not API-based. The `kb_*` tools operate on a local vault directory. Remote deployment requires file sync: git (recommended — versioned, conflict-resistant), Syncthing (real-time, no manual steps), SSHFS/NFS (transparent but adds filesystem RTT), or rsync (periodic, not real-time).

**MemPalace** is local-first — MCP stdio only, no HTTP server. To run remotely, either (a) run MemPalace on the same remote machine as the agent (access via SSH), (b) use the Docker image on a remote box with a mounted volume, or (c) wait for an HTTP server mode (not yet implemented). This is the same trade-off as Karpathy Wiki — local-first, sync-required for remote.

**Latency**: agentmemory has 4 synchronous Hermes hooks (prefetch, system_prompt_block, on_pre_compress, on_session_end) with a 5-second timeout — negligible on LAN (1-2ms) or same-region cloud (10-30ms). Honcho is async-by-default — writes are synchronous, reasoning is backgrounded. mem0's Hermes plugin uses zero-latency prefetch (background thread pre-fetches for the next turn, so retrieval adds no RTT to the critical path). Karpathy Wiki's `kb_*` calls pay filesystem RTT over a network mount. MemPalace's CLI subprocess calls add a small process-spawn overhead (~50ms) but no network RTT when local. In arena/rerank/merge mode, Janus-Hub queries all backends in parallel, so latency is max(backend_latencies) + fusion overhead.

**Recommended topology**: Janus-Hub and agents run on workstations or containers. agentmemory, Honcho, and mem0 backends run on a central HTTP server (or mem0 uses the managed cloud). Karpathy Wiki vault syncs via git between the server and workstations (so users can browse it in Obsidian locally). MemPalace runs locally on each agent machine via MCP stdio — its SQLite + ChromaDB data stays in `~/.mempalace/` on the same host as the agent. All five backends serve multiple agents, but MemPalace is per-machine (no centralized HTTP server).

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
- Pluggable Memory System — proxy mode (single backend, MCP + hook passthrough)

### Phase 4: Ecosystem
- Meta-harness generation
- Knowledge management (Graph-RAG)
- Pluggable Memory System — arena/rerank/merge/distill modes (multi-backend fusion)
- Plugin ecosystem development
- Community and documentation

## Enterprise Edition

An enterprise edition with multi-tenancy, PostgreSQL database, advanced security, and comprehensive analytics is planned as a separate commercial offering. See the enterprise tracker for details:

**Enterprise Tracker**: `~/Documents/2ndbrain/2ndbrain/Work/01 OandO/Business Ideas/Candidate Businesses/Me Too Ideas/AI Analytics Platform/janus-hub-enterprise-tracker.md`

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