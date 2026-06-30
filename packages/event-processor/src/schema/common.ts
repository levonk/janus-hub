/**
 * Common event structures shared across all AI agent event types
 */

export interface EventMetadata {
  /** Unique identifier for this event instance */
  eventId: string;
  /** Timestamp when the event was generated (ISO 8601) */
  timestamp: string;
  /** Source of the event (e.g., "claude-code", "codex", "custom") */
  source: string;
  /** Correlation ID for tracking related events */
  correlationId?: string;
  /** Event schema version for forward compatibility */
  schemaVersion: string;
  /** Additional metadata key-value pairs */
  metadata?: Record<string, unknown>;
}

export interface BaseEvent {
  /** Event metadata */
  metadata: EventMetadata;
  /** Event type identifier */
  eventType: string;
  /** Event payload specific to the event type */
  payload: unknown;
}

export interface EventValidationError {
  /** Path to the invalid field */
  path: string;
  /** Error message */
  message: string;
  /** Expected value or format */
  expected?: string;
  /** Actual value received */
  actual?: unknown;
}

export interface ValidationResult {
  /** Whether the event is valid */
  valid: boolean;
  /** List of validation errors */
  errors: EventValidationError[];
}

/**
 * Event source types
 */
export enum EventSource {
  CLAUDE_CODE = "claude-code",
  CODEX = "codex",
  CUSTOM = "custom",
}

/**
 * Event type categories
 */
export enum EventCategory {
  SESSION = "session",
  TOOL = "tool",
  CODE = "code",
  PROMPT = "prompt",
  NOTIFICATION = "notification",
}
