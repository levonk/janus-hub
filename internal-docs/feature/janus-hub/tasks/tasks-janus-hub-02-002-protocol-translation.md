---
story_id: "02-002"
story_title: "Protocol Translation Engine"
story_name: "protocol-translation"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 2
parallel_id: 2
branch: "feature/current/janus-hub/story-02-002-protocol-translation"
status: "todo"
assignee: ""
reviewer: ""
dependencies: ["01-002"]
parallel_safe: true
modules: ["packages/core"]
priority: "MUST"
risk_level: "high"
tags: ["feat", "backend", "proxy"]
due: "2026-07-08"
created_at: "2026-06-22"
updated_at: "2026-06-22"
---

## Summary

Implement protocol translation engine for converting between OpenAI and Anthropic API formats. Support custom protocol translation plugins, model name mapping, and response format normalization.

## Sub-Tasks

- [ ] Define OpenAI API request/response structures
- [ ] Define Anthropic API request/response structures
- [ ] Implement OpenAI to Anthropic request translator
- [ ] Implement Anthropic to OpenAI request translator
- [ ] Implement OpenAI to Anthropic response translator
- [ ] Implement Anthropic to OpenAI response translator
- [ ] Create model name mapping system (provider-specific model names)
- [ ] Implement response format normalization
- [ ] Define custom protocol translation plugin interface
- [ ] Implement pluggable endpoint configuration
- [ ] Add translation error handling and validation
- [ ] Create translation cache for performance
- [ ] Add translation metrics and logging
- [ ] Write unit tests for translation logic
- [ ] Document supported API formats and mappings

## Relevant Files

- `packages/core/src/translation/mod.rs` — Translation module
- `packages/core/src/translation/openai.rs` — OpenAI API structures
- `packages/core/src/translation/anthropic.rs` — Anthropic API structures
- `packages/core/src/translation/openai_to_anthropic.rs` — OpenAI→Anthropic translator
- `packages/core/src/translation/anthropic_to_openai.rs` — Anthropic→OpenAI translator
- `packages/core/src/translation/model_mapping.rs` — Model name mapping
- `packages/core/src/translation/plugin.rs` — Custom translation plugin interface
- `packages/core/src/translation/cache.rs` — Translation cache
- `packages/core/Cargo.toml` — Translation dependencies
- `config/model_mapping.yaml` — Model name mappings

## Acceptance Criteria

- [ ] OpenAI request structures match API specification
- [ ] Anthropic request structures match API specification
- [ ] Request translators handle all required fields
- [ ] Response translators handle streaming and non-streaming
- [ ] Model name mapping works bidirectionally
- [ ] Response normalization produces consistent format
- [ ] Custom translation plugin interface is extensible
- [ ] Translation cache improves performance
- [ ] Error handling provides clear error messages
- [ ] Unit tests cover translation scenarios
- [ ] API format documentation complete

## Test Plan

- Unit: `cargo test --package core --lib translation`
- Translation: Test with sample OpenAI/Anthropic requests
- Mapping: Verify model name mappings work correctly

## Observability

- Translation success/failure metrics
- Translation latency metrics
- Cache hit/miss metrics

## Compliance

- API specifications documented and referenced
- Translation errors don't leak sensitive data
- Model mapping documented for transparency

## Risks & Mitigations

- Risk: API spec changes break translation — Mitigation: Monitor API changes, version translation logic
- Risk: Translation errors cause data loss — Mitigation: Validate translations, add error recovery

## Dependencies

- 01-002: Database schema (for caching translation results)

## Notes

- Keep translation logic separate from proxy logic for testability
- Model mapping should support provider-specific features
- Consider adding support for more providers in future
- Translation should handle edge cases (missing fields, unknown models)
