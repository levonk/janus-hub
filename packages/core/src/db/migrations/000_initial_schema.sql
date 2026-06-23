-- Initial database schema for Janus-Hub platform
-- This migration creates all core tables with proper relationships and indexes

-- Enable foreign keys
PRAGMA foreign_keys = ON;

-- ============================================================================
-- TASKS TABLE
-- ============================================================================
CREATE TABLE IF NOT EXISTS tasks (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    status TEXT NOT NULL DEFAULT 'pending', -- pending, in_progress, review, completed, blocked
    parent_id TEXT,
    tags TEXT, -- JSON array of tags
    metadata TEXT, -- JSON metadata
    assignee TEXT,
    priority TEXT DEFAULT 'medium', -- low, medium, high, critical
    due_date TEXT, -- ISO 8601 date string
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    completed_at TEXT,
    FOREIGN KEY (parent_id) REFERENCES tasks(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks(status);
CREATE INDEX IF NOT EXISTS idx_tasks_parent_id ON tasks(parent_id);
CREATE INDEX IF NOT EXISTS idx_tasks_assignee ON tasks(assignee);
CREATE INDEX IF NOT EXISTS idx_tasks_due_date ON tasks(due_date);

-- ============================================================================
-- RESOURCE REGISTRY TABLES
-- ============================================================================

-- MCP Tools Registry
CREATE TABLE IF NOT EXISTS mcp_tools (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    description TEXT,
    server_url TEXT,
    server_name TEXT,
    tool_schema TEXT, -- JSON schema of the tool
    version TEXT,
    enabled INTEGER DEFAULT 1,
    metadata TEXT, -- JSON metadata
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_mcp_tools_name ON mcp_tools(name);
CREATE INDEX IF NOT EXISTS idx_mcp_tools_enabled ON mcp_tools(enabled);

-- Skills Registry
CREATE TABLE IF NOT EXISTS skills (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    description TEXT,
    version TEXT NOT NULL,
    skill_path TEXT NOT NULL,
    skill_type TEXT, -- builtin, custom, community
    enabled INTEGER DEFAULT 1,
    metadata TEXT, -- JSON metadata
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_skills_name ON skills(name);
CREATE INDEX IF NOT EXISTS idx_skills_version ON skills(version);
CREATE INDEX IF NOT EXISTS idx_skills_enabled ON skills(enabled);

-- Knowledge Registry
CREATE TABLE IF NOT EXISTS knowledge (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    content TEXT NOT NULL,
    knowledge_type TEXT, -- document, code, config, etc.
    source TEXT,
    tags TEXT, -- JSON array of tags
    metadata TEXT, -- JSON metadata
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_knowledge_type ON knowledge(knowledge_type);
CREATE INDEX IF NOT EXISTS idx_knowledge_tags ON knowledge(tags);

-- ============================================================================
-- EVENT PROCESSING TABLES
-- ============================================================================

-- Events
CREATE TABLE IF NOT EXISTS events (
    id TEXT PRIMARY KEY,
    event_type TEXT NOT NULL,
    source TEXT NOT NULL,
    payload TEXT NOT NULL, -- JSON payload
    correlation_id TEXT,
    processed INTEGER DEFAULT 0,
    error_message TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    processed_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_events_type ON events(event_type);
CREATE INDEX IF NOT EXISTS idx_events_source ON events(source);
CREATE INDEX IF NOT EXISTS idx_events_correlation_id ON events(correlation_id);
CREATE INDEX IF NOT EXISTS idx_events_processed ON events(processed);

-- Event Stubs
CREATE TABLE IF NOT EXISTS event_stubs (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    description TEXT,
    event_type TEXT NOT NULL,
    handler_config TEXT, -- JSON handler configuration
    enabled INTEGER DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_event_stubs_type ON event_stubs(event_type);
CREATE INDEX IF NOT EXISTS idx_event_stubs_enabled ON event_stubs(enabled);

-- Event Handlers
CREATE TABLE IF NOT EXISTS event_handlers (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    description TEXT,
    handler_type TEXT NOT NULL, -- webhook, plugin, custom
    handler_config TEXT, -- JSON handler configuration
    enabled INTEGER DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_event_handlers_type ON event_handlers(handler_type);
CREATE INDEX IF NOT EXISTS idx_event_handlers_enabled ON event_handlers(enabled);

-- ============================================================================
-- USER AND AUTHENTICATION TABLES
-- ============================================================================

-- Users
CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'user', -- admin, user, readonly
    enabled INTEGER DEFAULT 1,
    metadata TEXT, -- JSON metadata
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_users_username ON users(username);
CREATE INDEX IF NOT EXISTS idx_users_email ON users(email);
CREATE INDEX IF NOT EXISTS idx_users_role ON users(role);

-- Sessions
CREATE TABLE IF NOT EXISTS sessions (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    token TEXT NOT NULL UNIQUE,
    expires_at TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_sessions_user_id ON sessions(user_id);
CREATE INDEX IF NOT EXISTS idx_sessions_token ON sessions(token);
CREATE INDEX IF NOT EXISTS idx_sessions_expires_at ON sessions(expires_at);

-- API Tokens
CREATE TABLE IF NOT EXISTS api_tokens (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    token_hash TEXT NOT NULL UNIQUE,
    name TEXT,
    scopes TEXT, -- JSON array of scopes
    expires_at TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    last_used_at TEXT,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_api_tokens_user_id ON api_tokens(user_id);
CREATE INDEX IF NOT EXISTS idx_api_tokens_token_hash ON api_tokens(token_hash);

-- ============================================================================
-- NOTIFICATION TABLES
-- ============================================================================

-- Notifications
CREATE TABLE IF NOT EXISTS notifications (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    notification_type TEXT NOT NULL, -- discord, telegram, slack, email
    title TEXT NOT NULL,
    message TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending', -- pending, sent, failed
    metadata TEXT, -- JSON metadata
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    sent_at TEXT,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_notifications_user_id ON notifications(user_id);
CREATE INDEX IF NOT EXISTS idx_notifications_type ON notifications(notification_type);
CREATE INDEX IF NOT EXISTS idx_notifications_status ON notifications(status);

-- Notification Queue
CREATE TABLE IF NOT EXISTS notification_queue (
    id TEXT PRIMARY KEY,
    notification_id TEXT NOT NULL,
    queue_status TEXT NOT NULL DEFAULT 'queued', -- queued, processing, completed, failed
    retry_count INTEGER DEFAULT 0,
    error_message TEXT,
    scheduled_at TEXT NOT NULL DEFAULT (datetime('now')),
    processed_at TEXT,
    FOREIGN KEY (notification_id) REFERENCES notifications(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_notification_queue_status ON notification_queue(queue_status);
CREATE INDEX IF NOT EXISTS idx_notification_queue_scheduled_at ON notification_queue(scheduled_at);

-- ============================================================================
-- HARNESS EXECUTION TABLES
-- ============================================================================

-- Harnesses
CREATE TABLE IF NOT EXISTS harnesses (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    description TEXT,
    harness_config TEXT NOT NULL, -- JSON harness configuration
    enabled INTEGER DEFAULT 1,
    metadata TEXT, -- JSON metadata
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_harnesses_name ON harnesses(name);
CREATE INDEX IF NOT EXISTS idx_harnesses_enabled ON harnesses(enabled);

-- Harness Runs
CREATE TABLE IF NOT EXISTS harness_runs (
    id TEXT PRIMARY KEY,
    harness_id TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending', -- pending, running, completed, failed
    input_data TEXT, -- JSON input data
    output_data TEXT, -- JSON output data
    error_message TEXT,
    started_at TEXT,
    completed_at TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (harness_id) REFERENCES harnesses(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_harness_runs_harness_id ON harness_runs(harness_id);
CREATE INDEX IF NOT EXISTS idx_harness_runs_status ON harness_runs(status);
CREATE INDEX IF NOT EXISTS idx_harness_runs_created_at ON harness_runs(created_at);

-- Harness State
CREATE TABLE IF NOT EXISTS harness_state (
    id TEXT PRIMARY KEY,
    harness_run_id TEXT NOT NULL,
    state_key TEXT NOT NULL,
    state_value TEXT NOT NULL, -- JSON state value
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (harness_run_id) REFERENCES harness_runs(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_harness_state_run_id ON harness_state(harness_run_id);
CREATE INDEX IF NOT EXISTS idx_harness_state_key ON harness_state(state_key);

-- ============================================================================
-- AUDIT TABLE (for compliance)
-- ============================================================================
CREATE TABLE IF NOT EXISTS audit_log (
    id TEXT PRIMARY KEY,
    user_id TEXT,
    action TEXT NOT NULL,
    resource_type TEXT NOT NULL,
    resource_id TEXT NOT NULL,
    changes TEXT, -- JSON changes
    ip_address TEXT,
    user_agent TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE SET NULL
);

CREATE INDEX IF NOT EXISTS idx_audit_log_user_id ON audit_log(user_id);
CREATE INDEX IF NOT EXISTS idx_audit_log_action ON audit_log(action);
CREATE INDEX IF NOT EXISTS idx_audit_log_resource ON audit_log(resource_type, resource_id);
CREATE INDEX IF NOT EXISTS idx_audit_log_created_at ON audit_log(created_at);