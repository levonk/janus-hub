// Database schema definitions and constants
// This file defines table names, column names, and schema-related constants

pub const TABLE_TASKS: &str = "tasks";
pub const TABLE_MCP_TOOLS: &str = "mcp_tools";
pub const TABLE_SKILLS: &str = "skills";
pub const TABLE_KNOWLEDGE: &str = "knowledge";
pub const TABLE_EVENTS: &str = "events";
pub const TABLE_EVENT_STUBS: &str = "event_stubs";
pub const TABLE_EVENT_HANDLERS: &str = "event_handlers";
pub const TABLE_USERS: &str = "users";
pub const TABLE_SESSIONS: &str = "sessions";
pub const TABLE_API_TOKENS: &str = "api_tokens";
pub const TABLE_NOTIFICATIONS: &str = "notifications";
pub const TABLE_NOTIFICATION_QUEUE: &str = "notification_queue";
pub const TABLE_HARNESSES: &str = "harnesses";
pub const TABLE_HARNESS_RUNS: &str = "harness_runs";
pub const TABLE_HARNESS_STATE: &str = "harness_state";
pub const TABLE_AUDIT_LOG: &str = "audit_log";

// Task status constants
pub const TASK_STATUS_PENDING: &str = "pending";
pub const TASK_STATUS_IN_PROGRESS: &str = "in_progress";
pub const TASK_STATUS_REVIEW: &str = "review";
pub const TASK_STATUS_COMPLETED: &str = "completed";
pub const TASK_STATUS_BLOCKED: &str = "blocked";

// Task priority constants
pub const TASK_PRIORITY_LOW: &str = "low";
pub const TASK_PRIORITY_MEDIUM: &str = "medium";
pub const TASK_PRIORITY_HIGH: &str = "high";
pub const TASK_PRIORITY_CRITICAL: &str = "critical";

// Event status constants
pub const EVENT_STATUS_PENDING: &str = "pending";
pub const EVENT_STATUS_PROCESSED: &str = "processed";
pub const EVENT_STATUS_FAILED: &str = "failed";

// Notification status constants
pub const NOTIFICATION_STATUS_PENDING: &str = "pending";
pub const NOTIFICATION_STATUS_SENT: &str = "sent";
pub const NOTIFICATION_STATUS_FAILED: &str = "failed";

// Notification queue status constants
pub const QUEUE_STATUS_QUEUED: &str = "queued";
pub const QUEUE_STATUS_PROCESSING: &str = "processing";
pub const QUEUE_STATUS_COMPLETED: &str = "completed";
pub const QUEUE_STATUS_FAILED: &str = "failed";

// Harness run status constants
pub const HARNESS_STATUS_PENDING: &str = "pending";
pub const HARNESS_STATUS_RUNNING: &str = "running";
pub const HARNESS_STATUS_COMPLETED: &str = "completed";
pub const HARNESS_STATUS_FAILED: &str = "failed";

// User role constants
pub const USER_ROLE_ADMIN: &str = "admin";
pub const USER_ROLE_USER: &str = "user";
pub const USER_ROLE_READONLY: &str = "readonly";