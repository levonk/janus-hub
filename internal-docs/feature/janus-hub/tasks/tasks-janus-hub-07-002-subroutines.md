---
story_id: "07-002"
story_title: "Harness Subroutines System"
story_name: "subroutines"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 7
parallel_id: 2
branch: "feature/current/janus-hub/story-07-002-subroutines"
status: "todo"
assignee: ""
reviewer: ""
dependencies: ["07-001"]
parallel_safe: true
modules: ["packages/harness-engine"]
priority: "MUST"
risk_level: "medium"
tags: ["feat", "backend", "harness"]
due: "2026-08-12"
created_at: "2026-06-22"
updated_at: "2026-06-22"
---

## Summary

Implement harness subroutines system with individual control flow, CLI execution capabilities, AI interaction capabilities, human-in-the-loop checkpoints, conditional logic, heuristical and fuzzy logic support, and looping constructs.

## Sub-Tasks

- [ ] Define subroutine interface (execute, validate, get_capabilities)
- [ ] Implement CLI execution subroutine
- [ ] Implement AI interaction subroutine
- [ ] Implement human-in-the-loop checkpoint subroutine
- [ ] Add conditional logic subroutine
- [ ] Implement heuristical and fuzzy logic subroutine
- [ ] Create looping constructs subroutine
- [ ] Implement subroutine composition
- [ ] Add subroutine state management
- [ ] Create subroutine error handling
- [ ] Implement subroutine timeout handling
- [ ] Add subroutine retry logic
- [ ] Create subroutine validation
- [ ] Write unit tests for subroutines
- [ ] Document subroutine development and usage

## Relevant Files

- `packages/harness-engine/src/subroutines/mod.rs` — Subroutines module
- `packages/harness-engine/src/subroutines/interface.rs` — Subroutine interface
- `packages/harness-engine/src/subroutines/cli.rs` — CLI execution
- `packages/harness-engine/src/subroutines/ai.rs` — AI interaction
- `packages/harness-engine/src/subroutines/hitl.rs` — Human-in-the-loop
- `packages/harness-engine/src/subroutines/conditional.rs` — Conditional logic
- `packages/harness-engine/src/subroutines/heuristic.rs` — Heuristical logic
- `packages/harness-engine/src/subroutines/looping.rs` — Looping constructs
- `packages/harness-engine/src/subroutines/composition.rs` — Subroutine composition
- `packages/harness-engine/src/subroutines/state.rs` — State management
- `packages/harness-engine/Cargo.toml` — Subroutine dependencies
- `config/subroutines.yaml` — Subroutine configuration

## Acceptance Criteria

- [ ] Subroutine interface defines required methods
- [ ] CLI execution runs commands correctly
- [ ] AI interaction communicates with AI providers
- [ ] Human-in-the-loop checkpoints wait for approval
- [ ] Conditional logic evaluates conditions
- [ ] Heuristical logic handles fuzzy matching
- [ ] Looping constructs support iteration
- [ ] Subroutine composition works
- [ ] State management persists across execution
- [ ] Error handling prevents cascading failures
- [ ] Timeout handling prevents hanging
- [ ] Unit tests cover subroutine operations
- [ ] Subroutine development documented

## Test Plan

- Unit: `cargo test --package harness-engine --lib subroutines`
- Integration: Test subroutine composition
- CLI: Test CLI execution with real commands

## Observability

- Subroutine execution metrics
- Subroutine error rates
- Human-in-the-loop metrics
- Loop iteration metrics

## Compliance

- CLI execution validated and sandboxed
- AI interaction authenticated
- Human-in-the-loop audit trail
- Subroutine security guidelines

## Risks & Mitigations

- Risk: CLI command injection — Mitigation: Input validation, sandboxing
- Risk: AI interaction failures — Mitigation: Retry logic, error handling

## Dependencies

- 07-001: Harness Engine Core (subroutines run within harness engine)

## Notes

- CLI execution should support timeout and resource limits
- AI interaction should support multiple providers
- Human-in-the-loop should integrate with notification system
- Consider adding subroutine templates for common patterns
