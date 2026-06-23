---
story_id: "02-002"
story_title: "Protocol Translation Engine"
story_name: "protocol-translation"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 2
parallel_id: 2
branch: "feature/current/janus-hub/story-02-002-protocol-translation"
status: "in_progress"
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

- [x] Define OpenAI API request/response structures
- [x] Define Anthropic API request/response structures
- [x] Implement OpenAI to Anthropic request translator
- [x] Implement Anthropic to OpenAI request translator
- [x] Implement OpenAI to Anthropic response translator
- [x] Implement Anthropic to OpenAI response translator
- [x] Create model name mapping system (provider-specific model names)
- [x] Implement response format normalization
- [x] Define custom protocol translation plugin interface
- [x] Implement pluggable endpoint configuration
- [x] Add translation error handling and validation
- [x] Create translation cache for performance
- [x] Add translation metrics and logging
- [x] Write unit tests for translation logic
- [x] Document supported API formats and mappings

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

- [x] OpenAI request structures match API specification
- [x] Anthropic request structures match API specification
- [x] Request translators handle all required fields
- [x] Response translators handle streaming and non-streaming
- [x] Model name mapping works bidirectionally
- [x] Response normalization produces consistent format
- [x] Custom translation plugin interface is extensible
- [x] Translation cache improves performance
- [x] Error handling provides clear error messages
- [x] Unit tests cover translation scenarios
- [x] API format documentation complete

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
