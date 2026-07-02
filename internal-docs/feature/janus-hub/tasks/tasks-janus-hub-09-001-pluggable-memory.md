---
story_id: "09-001"
story_title: "Pluggable Memory System"
story_name: "pluggable-memory"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 3
parallel_id: 1
branch: "feature/current/janus-hub/story-09-001-pluggable-memory"
status: "todo"
assignee: ""
reviewer: ""
dependencies: ["06-001", "04-001"]
parallel_safe: true
modules: ["packages/core", "packages/plugin-interface"]
priority: "SHOULD"
risk_level: "medium"
tags: ["feat", "backend", "memory", "mcp", "proxy"]
due: ""
created_at: "2026-06-29"
updated_at: "2026-06-29"
---

## Summary

Implement a pluggable memory system that acts as a proxy/arena/rerank/merge/distill layer between AI agents and one or more memory backends (agentmemory, Honcho, Karpathy LLM Wiki, MemPalace, mem0). The plugin proxies both MCP tools and agent lifecycle hooks to configured backends, with optional RRF fusion and BGE/LLM reranking across backends.

## Operating Modes

- **Proxy**: Routes to a single configured backend (transparent passthrough)
- **Arena**: Fans out to all backends, returns results side-by-side with source tags
- **Rerank**: Fans out, fuses with RRF, reranks top-K with BGE/LLM reranker
- **Merge**: Fans out, normalizes schemas, fuses with RRF, returns unified result set
- **Distill**: Logs arena/rerank winners, replicates winning memories to all backends

## Backends

- [agentmemory](https://github.com/rohitg00/agentmemory) — Memory engine + MCP (SQLite, hybrid search, 12 hooks)
- [Honcho](https://github.com/plastic-labs/honcho) — Reasoning-first server (PostgreSQL + pgvector, peer model, dialectic)
- [Karpathy LLM Wiki](https://github.com/harrylabsj/llm-wiki-karpathy-plugin) — File-based wiki compiler (markdown, Obsidian-native)
- [MemPalace](https://github.com/MemPalace/mempalace) — Verbatim memory + temporal KG (SQLite + ChromaDB, local-first, 96.6% R@5, auto-save hooks for Claude Code/Codex/Cursor)
- [mem0](https://github.com/mem0ai/mem0) — Universal memory layer (Qdrant + 20+ vector stores, multi-signal retrieval, entity linking, managed cloud SOC 2/HIPAA, 20+ framework integrations, 10M-token scale, Hermes plugin with zero-latency prefetch)

## Sub-Tasks

- [ ] Define memory backend adapter trait (write, search, retrieve, hook_forward)
- [ ] Implement agentmemory adapter (REST API client)
- [ ] Implement Honcho adapter (REST API client)
- [ ] Implement Karpathy Wiki adapter (CLI/MCP client)
- [ ] Implement MemPalace adapter (CLI subprocess / Python API client — no HTTP server, MCP stdio only)
- [ ] Implement mem0 adapter (REST API client — managed cloud or self-hosted, 4-dimensional scoping: user_id + agent_id + app_id + run_id)
- [ ] Implement proxy mode (single-backend passthrough)
- [ ] Implement arena mode (fan-out + source-tagged results)
- [ ] Implement RRF fusion (port from agentmemory hybrid-search.ts)
- [ ] Implement merge mode (schema normalization + RRF)
- [ ] Implement BGE reranker integration (via Ollama)
- [ ] Implement LLM reranker integration (via inference proxy)
- [ ] Implement distill mode (winner logging + cross-backend replication)
- [ ] Implement MCP tool proxying (unified memory_search/memory_save/memory_context)
- [ ] Implement hook proxying (forward lifecycle hooks to backends via event processor)
- [ ] Implement context injection (prefetch + inject before LLM calls)
- [ ] Add configuration schema (YAML: mode, backends, rerank, rrf, distill, hooks)
- [ ] Add GraphQL API for memory operations
- [ ] Add memory analytics (per-backend win rate, fusion stats, distill log)
- [ ] Add health monitoring for each backend
- [ ] Write integration tests (proxy, arena, rerank, merge, distill)

## Dependencies

- Story 06-001 (MCP Registry & Proxy) — the memory plugin integrates with the MCP registry
- Story 04-001 (Event Webhook) — hook proxying uses the event processing layer

## Design Notes

- The plugin is a Janus-Hub plugin (implements `packages/plugin-interface`), not a separate service
- In proxy mode with a single backend, overhead is negligible (one extra HTTP hop)
- In arena/rerank/merge mode, latency is max(backend_latencies) + fusion overhead; backends queried in parallel
- RRF fusion code can be ported from agentmemory's `src/state/hybrid-search.ts`
- BGE reranker runs locally via Ollama (`bge-reranker-v2-m3`); LLM reranker uses the inference proxy
- Distill log is JSONL (one line per query with winner + scores); replication uses each backend's native write API
- **Remote backends**: agentmemory, Honcho, and mem0 are HTTP-only — all hooks, MCP tools, and SDK calls work identically over the network. agentmemory has built-in bearer auth + HTTPS guard (`AGENTMEMORY_REQUIRE_HTTPS=1`). Honcho's managed service proves remote deployment is the designed model. mem0's managed cloud (`app.mem0.ai`, SOC 2/HIPAA) is the default deployment — automatic scaling, audit logs, webhooks. Karpathy Wiki requires file sync (git recommended, Syncthing for real-time, SSHFS for transparent mount). MemPalace is local-first (MCP stdio, no HTTP server) — runs on the same machine as the agent, or via SSH/Docker to a remote box. All five can serve multiple agents across multiple machines, but MemPalace is per-machine (no centralized HTTP server).
