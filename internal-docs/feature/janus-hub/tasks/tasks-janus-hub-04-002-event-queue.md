---
story_id: "04-002"
story_title: "Async Event Queue Processing"
story_name: "event-queue"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 4
parallel_id: 2
branch: "feature/current/janus-hub/story-04-002-event-queue"
status: "todo"
assignee: ""
reviewer: ""
dependencies: ["04-001"]
parallel_safe: true
modules: ["packages/event-processor"]
priority: "MUST"
risk_level: "high"
tags: ["feat", "backend", "events"]
due: "2026-07-22"
created_at: "2026-06-22"
updated_at: "2026-06-22"
---

## Summary

Implement async event queue processing with RabbitMQ/Kafka integration, worker pools for parallel processing, event retry and failure handling, dead letter queue, and event processing metrics.

## Sub-Tasks

- [ ] Integrate RabbitMQ/Kafka client library
- [ ] Implement event queue producer (enqueue events)
- [ ] Implement event queue consumer (dequeue events)
- [ ] Create worker pool for parallel event processing
- [ ] Implement event priority and ordering guarantees
- [ ] Add event retry logic with exponential backoff
- [ ] Implement dead letter queue for failed events
- [ ] Add event processing metrics and monitoring
- [ ] Implement queue health monitoring
- [ ] Add queue configuration (queue names, prefetch counts)
- [ ] Implement graceful shutdown for queue consumers
- [ ] Add event batch processing support
- [ ] Create queue management utilities (purge, inspect)
- [ ] Write integration tests for queue processing
- [ ] Document queue configuration and operations

## Relevant Files

- `packages/event-processor/src/queue/mod.rs` — Queue module
- `packages/event-processor/src/queue/producer.rs` — Queue producer
- `packages/event-processor/src/queue/consumer.rs` — Queue consumer
- `packages/event-processor/src/queue/worker.rs` — Worker pool
- `packages/event-processor/src/queue/retry.rs` — Retry logic
- `packages/event-processor/src/queue/dlq.rs` — Dead letter queue
- `packages/event-processor/src/queue/health.rs` — Queue health monitoring
- `packages/event-processor/src/queue/config.rs` — Queue configuration
- `packages/event-processor/Cargo.toml` — Queue dependencies
- `config/queue.yaml` — Queue configuration

## Acceptance Criteria

- [ ] Queue producer successfully enqueues events
- [ ] Queue consumer processes events from queue
- [ ] Worker pool processes events in parallel
- [ ] Event priority and ordering preserved
- [ ] Retry logic handles transient failures
- [ ] Dead letter queue captures failed events
- [ ] Queue health monitoring reports status
- [ ] Graceful shutdown stops consumers cleanly
- [ ] Batch processing improves throughput
- [ ] Integration tests verify queue behavior
- [ ] Queue configuration documented

## Test Plan

- Unit: `cargo test --package event-processor --lib queue`
- Integration: Test with RabbitMQ/Kafka instance
- Load: Test with high event volume

## Observability

- Queue depth metrics
- Event processing latency metrics
- Worker pool utilization metrics
- Retry and DLQ metrics

## Compliance

- Event retention policies enforced
- Dead letter queue processing documented
- Queue security (authentication, TLS)

## Risks & Mitigations

- Risk: Queue broker failure — Mitigation: Implement circuit breaker, fallback to sync processing
- Risk: Event processing backlog — Mitigation: Monitor queue depth, scale workers

## Dependencies

- 04-001: Event Ingestion Webhook (events to queue come from webhook)

## Notes

- Start with RabbitMQ, add Kafka support later if needed
- Worker pool size should be configurable
- Consider adding event batching for high-throughput scenarios
- Dead letter queue should have alerting for manual intervention
