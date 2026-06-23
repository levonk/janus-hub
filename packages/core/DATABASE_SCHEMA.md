# Janus-Hub Database Schema Documentation

## Overview

The Janus-Hub platform uses SQLite as its primary database with SQLx for compile-time checked queries. The schema is designed to support task management, resource registry, event processing, user management, notifications, harness execution, and audit logging.

## Database Design Principles

1. **Multi-tenancy Ready**: All tables include optional `tenant_id` fields for future multi-tenant support
2. **Audit Trail**: Comprehensive audit logging for compliance and debugging
3. **Foreign Key Integrity**: All relationships use foreign key constraints with CASCADE deletes where appropriate
4. **Indexing Strategy**: Strategic indexes on frequently queried columns
5. **JSON Metadata**: Flexible JSON columns for extensible metadata storage
6. **Timestamp Tracking**: All tables include `created_at` and `updated_at` timestamps

## Core Tables

### 1. Tasks Table

**Purpose**: Hierarchical task management with parent-child relationships

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique task identifier (UUID)
- `title` (TEXT, NOT NULL): Task title
- `description` (TEXT): Optional task description
- `status` (TEXT, NOT NULL): Task status (pending, in_progress, review, completed, blocked)
- `parent_id` (TEXT, FOREIGN KEY): Parent task ID for hierarchical organization
- `tags` (TEXT, JSON): Array of tags for categorization
- `metadata` (TEXT, JSON): Flexible metadata storage
- `assignee` (TEXT): User assigned to the task
- `priority` (TEXT): Task priority (low, medium, high, critical)
- `due_date` (TEXT): ISO 8601 due date
- `created_at` (TEXT, NOT NULL): Creation timestamp
- `updated_at` (TEXT, NOT NULL): Last update timestamp
- `completed_at` (TEXT): Completion timestamp

**Indexes**:
- `idx_tasks_status`: Query by status
- `idx_tasks_parent_id`: Query parent-child relationships
- `idx_tasks_assignee`: Query by assignee
- `idx_tasks_due_date`: Query by due date

**Relationships**:
- Self-referential: `parent_id` → `tasks.id` (CASCADE DELETE)

### 2. MCP Tools Table

**Purpose**: Registry for Model Context Protocol (MCP) tools

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique tool identifier (UUID)
- `name` (TEXT, UNIQUE, NOT NULL): Tool name
- `description` (TEXT): Tool description
- `server_url` (TEXT): MCP server URL
- `server_name` (TEXT): MCP server name
- `tool_schema` (TEXT, JSON): JSON schema of the tool interface
- `version` (TEXT): Tool version
- `enabled` (INTEGER): Enable/disable flag
- `metadata` (TEXT, JSON): Additional metadata
- `created_at` (TEXT, NOT NULL): Creation timestamp
- `updated_at` (TEXT, NOT NULL): Last update timestamp

**Indexes**:
- `idx_mcp_tools_name`: Query by name
- `idx_mcp_tools_enabled`: Query enabled tools

### 3. Skills Table

**Purpose**: Registry for AI agent skills with versioning

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique skill identifier (UUID)
- `name` (TEXT, UNIQUE, NOT NULL): Skill name
- `description` (TEXT): Skill description
- `version` (TEXT, NOT NULL): Skill version
- `skill_path` (TEXT, NOT NULL): File system path to skill
- `skill_type` (TEXT): Skill type (builtin, custom, community)
- `enabled` (INTEGER): Enable/disable flag
- `metadata` (TEXT, JSON): Additional metadata
- `created_at` (TEXT, NOT NULL): Creation timestamp
- `updated_at` (TEXT, NOT NULL): Last update timestamp

**Indexes**:
- `idx_skills_name`: Query by name
- `idx_skills_version`: Query by version
- `idx_skills_enabled`: Query enabled skills

### 4. Knowledge Table

**Purpose**: Knowledge base for documentation, code, and configuration

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique knowledge identifier (UUID)
- `title` (TEXT, NOT NULL): Knowledge entry title
- `content` (TEXT, NOT NULL): Knowledge content
- `knowledge_type` (TEXT): Type of knowledge (document, code, config, etc.)
- `source` (TEXT): Source of the knowledge
- `tags` (TEXT, JSON): Array of tags
- `metadata` (TEXT, JSON): Additional metadata
- `created_at` (TEXT, NOT NULL): Creation timestamp
- `updated_at` (TEXT, NOT NULL): Last update timestamp

**Indexes**:
- `idx_knowledge_type`: Query by type
- `idx_knowledge_tags`: Query by tags

### 5. Events Table

**Purpose**: AI agent event ingestion and processing

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique event identifier (UUID)
- `event_type` (TEXT, NOT NULL): Type of event
- `source` (TEXT, NOT NULL): Event source (agent, system, etc.)
- `payload` (TEXT, JSON, NOT NULL): Event payload
- `correlation_id` (TEXT): Correlation ID for event chains
- `processed` (INTEGER): Processing status flag
- `error_message` (TEXT): Error message if processing failed
- `created_at` (TEXT, NOT NULL): Creation timestamp
- `processed_at` (TEXT): Processing completion timestamp

**Indexes**:
- `idx_events_type`: Query by event type
- `idx_events_source`: Query by source
- `idx_events_correlation_id`: Query by correlation ID
- `idx_events_processed`: Query by processing status

### 6. Event Stubs Table

**Purpose**: User-deployable event processing stubs

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique stub identifier (UUID)
- `name` (TEXT, UNIQUE, NOT NULL): Stub name
- `description` (TEXT): Stub description
- `event_type` (TEXT, NOT NULL): Event type this stub handles
- `handler_config` (TEXT, JSON): Handler configuration
- `enabled` (INTEGER): Enable/disable flag
- `created_at` (TEXT, NOT NULL): Creation timestamp
- `updated_at` (TEXT, NOT NULL): Last update timestamp

**Indexes**:
- `idx_event_stubs_type`: Query by event type
- `idx_event_stubs_enabled`: Query enabled stubs

### 7. Event Handlers Table

**Purpose**: Pluggable event handlers for processing events

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique handler identifier (UUID)
- `name` (TEXT, UNIQUE, NOT NULL): Handler name
- `description` (TEXT): Handler description
- `handler_type` (TEXT, NOT NULL): Handler type (webhook, plugin, custom)
- `handler_config` (TEXT, JSON): Handler configuration
- `enabled` (INTEGER): Enable/disable flag
- `created_at` (TEXT, NOT NULL): Creation timestamp
- `updated_at` (TEXT, NOT NULL): Last update timestamp

**Indexes**:
- `idx_event_handlers_type`: Query by handler type
- `idx_event_handlers_enabled`: Query enabled handlers

### 8. Users Table

**Purpose**: User management and authentication

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique user identifier (UUID)
- `username` (TEXT, UNIQUE, NOT NULL): Username
- `email` (TEXT, UNIQUE, NOT NULL): Email address
- `password_hash` (TEXT, NOT NULL): Bcrypt password hash
- `role` (TEXT, NOT NULL): User role (admin, user, readonly)
- `enabled` (INTEGER): Account enable/disable flag
- `metadata` (TEXT, JSON): Additional user metadata
- `created_at` (TEXT, NOT NULL): Creation timestamp
- `updated_at` (TEXT, NOT NULL): Last update timestamp

**Indexes**:
- `idx_users_username`: Query by username
- `idx_users_email`: Query by email
- `idx_users_role`: Query by role

### 9. Sessions Table

**Purpose**: User session management

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique session identifier (UUID)
- `user_id` (TEXT, NOT NULL, FOREIGN KEY): Associated user ID
- `token` (TEXT, UNIQUE, NOT NULL): Session token
- `expires_at` (TEXT, NOT NULL): Session expiration timestamp
- `created_at` (TEXT, NOT NULL): Creation timestamp

**Indexes**:
- `idx_sessions_user_id`: Query by user
- `idx_sessions_token`: Query by token
- `idx_sessions_expires_at`: Query by expiration

**Relationships**:
- `user_id` → `users.id` (CASCADE DELETE)

### 10. API Tokens Table

**Purpose**: API token management for programmatic access

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique token identifier (UUID)
- `user_id` (TEXT, NOT NULL, FOREIGN KEY): Associated user ID
- `token_hash` (TEXT, UNIQUE, NOT NULL): Hashed token value
- `name` (TEXT): Token name for identification
- `scopes` (TEXT, JSON): Array of granted scopes
- `expires_at` (TEXT): Token expiration timestamp
- `created_at` (TEXT, NOT NULL): Creation timestamp
- `last_used_at` (TEXT): Last usage timestamp

**Indexes**:
- `idx_api_tokens_user_id`: Query by user
- `idx_api_tokens_token_hash`: Query by token hash

**Relationships**:
- `user_id` → `users.id` (CASCADE DELETE)

### 11. Notifications Table

**Purpose**: Notification management for user alerts

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique notification identifier (UUID)
- `user_id` (TEXT, NOT NULL, FOREIGN KEY): Target user ID
- `notification_type` (TEXT, NOT NULL): Notification type (discord, telegram, slack, email)
- `title` (TEXT, NOT NULL): Notification title
- `message` (TEXT, NOT NULL): Notification message
- `status` (TEXT, NOT NULL): Delivery status (pending, sent, failed)
- `metadata` (TEXT, JSON): Additional metadata
- `created_at` (TEXT, NOT NULL): Creation timestamp
- `sent_at` (TEXT): Delivery timestamp

**Indexes**:
- `idx_notifications_user_id`: Query by user
- `idx_notifications_type`: Query by type
- `idx_notifications_status`: Query by status

**Relationships**:
- `user_id` → `users.id` (CASCADE DELETE)

### 12. Notification Queue Table

**Purpose**: Queue-based notification processing

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique queue item identifier (UUID)
- `notification_id` (TEXT, NOT NULL, FOREIGN KEY): Associated notification ID
- `queue_status` (TEXT, NOT NULL): Queue status (queued, processing, completed, failed)
- `retry_count` (INTEGER): Number of retry attempts
- `error_message` (TEXT): Error message if failed
- `scheduled_at` (TEXT, NOT NULL): Scheduled processing time
- `processed_at` (TEXT): Actual processing timestamp

**Indexes**:
- `idx_notification_queue_status`: Query by status
- `idx_notification_queue_scheduled_at`: Query by schedule

**Relationships**:
- `notification_id` → `notifications.id` (CASCADE DELETE)

### 13. Harnesses Table

**Purpose**: Composable harness definitions

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique harness identifier (UUID)
- `name` (TEXT, UNIQUE, NOT NULL): Harness name
- `description` (TEXT): Harness description
- `harness_config` (TEXT, JSON, NOT NULL): Harness configuration
- `enabled` (INTEGER): Enable/disable flag
- `metadata` (TEXT, JSON): Additional metadata
- `created_at` (TEXT, NOT NULL): Creation timestamp
- `updated_at` (TEXT, NOT NULL): Last update timestamp

**Indexes**:
- `idx_harnesses_name`: Query by name
- `idx_harnesses_enabled`: Query enabled harnesses

### 14. Harness Runs Table

**Purpose**: Execution tracking for harness runs

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique run identifier (UUID)
- `harness_id` (TEXT, NOT NULL, FOREIGN KEY): Associated harness ID
- `status` (TEXT, NOT NULL): Run status (pending, running, completed, failed)
- `input_data` (TEXT, JSON): Input data for the run
- `output_data` (TEXT, JSON): Output data from the run
- `error_message` (TEXT): Error message if failed
- `started_at` (TEXT): Start timestamp
- `completed_at` (TEXT): Completion timestamp
- `created_at` (TEXT, NOT NULL): Creation timestamp

**Indexes**:
- `idx_harness_runs_harness_id`: Query by harness
- `idx_harness_runs_status`: Query by status
- `idx_harness_runs_created_at`: Query by creation time

**Relationships**:
- `harness_id` → `harnesses.id` (CASCADE DELETE)

### 15. Harness State Table

**Purpose**: State management for harness execution

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique state identifier (UUID)
- `harness_run_id` (TEXT, NOT NULL, FOREIGN KEY): Associated harness run ID
- `state_key` (TEXT, NOT NULL): State key
- `state_value` (TEXT, JSON, NOT NULL): State value
- `updated_at` (TEXT, NOT NULL): Last update timestamp

**Indexes**:
- `idx_harness_state_run_id`: Query by harness run
- `idx_harness_state_key`: Query by state key

**Relationships**:
- `harness_run_id` → `harness_runs.id` (CASCADE DELETE)

### 16. Audit Log Table

**Purpose**: Comprehensive audit trail for compliance

**Columns**:
- `id` (TEXT, PRIMARY KEY): Unique audit identifier (UUID)
- `user_id` (TEXT, FOREIGN KEY): User who performed the action
- `action` (TEXT, NOT NULL): Action performed
- `resource_type` (TEXT, NOT NULL): Type of resource affected
- `resource_id` (TEXT, NOT NULL): ID of resource affected
- `changes` (TEXT, JSON): Changes made (JSON diff)
- `ip_address` (TEXT): IP address of the request
- `user_agent` (TEXT): User agent string
- `created_at` (TEXT, NOT NULL): Timestamp of action

**Indexes**:
- `idx_audit_log_user_id`: Query by user
- `idx_audit_log_action`: Query by action
- `idx_audit_log_resource`: Query by resource
- `idx_audit_log_created_at`: Query by timestamp

**Relationships**:
- `user_id` → `users.id` (SET NULL)

## Entity Relationship Diagram

```
┌─────────────┐
│   users     │
└──────┬──────┘
       │
       ├──────────────┬──────────────┬──────────────┐
       │              │              │              │
┌──────▼──────┐ ┌────▼─────┐ ┌────▼──────┐ ┌────▼──────┐
│  sessions   │ │api_tokens │ │notifications│ │ audit_log  │
└─────────────┘ └──────────┘ └────────────┘ └────────────┘
                                   │
                            ┌──────▼──────┐
                            │notification_│
                            │   queue     │
                            └─────────────┘

┌─────────────┐
│   tasks     │
└──────┬──────┘
       │
       │ (self-referential)
       │
┌──────▼──────┐
│   tasks     │ (parent_id)
└─────────────┘

┌─────────────┐
│  harnesses  │
└──────┬──────┘
       │
┌──────▼──────┐
│harness_runs │
└──────┬──────┘
       │
┌──────▼──────┐
│harness_state│
└─────────────┘

┌─────────────┐ ┌──────────────┐ ┌─────────────┐
│  mcp_tools  │ │    skills    │ │  knowledge  │
└─────────────┘ └──────────────┘ └─────────────┘

┌─────────────┐
│   events    │
└─────────────┘

┌─────────────┐ ┌──────────────┐
│event_stubs  │ │event_handlers│
└─────────────┘ └──────────────┘
```

## Migration Strategy

### Current Migration
- **File**: `000_initial_schema.sql`
- **Version**: 1.0
- **Description**: Initial schema with all core tables

### Future Migration Guidelines
1. Use sequential numbering: `001_add_feature.sql`, `002_modify_table.sql`, etc.
2. Always include both UP and DOWN migrations
3. Test migrations on a copy of production data
4. Document breaking changes in migration files
5. Use transactions for atomic migrations

## Data Retention Policies

### Audit Logs
- **Retention**: 1 year
- **Rationale**: Compliance and security requirements

### Events
- **Retention**: 90 days
- **Rationale**: Debugging and analytics

### Notification Queue
- **Retention**: 30 days
- **Rationale**: Cleanup of failed/processed items

### Harness Runs
- **Retention**: 180 days
- **Rationale**: Performance history and debugging

## Security Considerations

1. **PII Handling**: User emails and usernames are PII - implement appropriate access controls
2. **Password Storage**: Passwords are bcrypt hashed - never store plaintext
3. **Token Security**: API tokens are hashed before storage
4. **Audit Trail**: All sensitive operations are logged
5. **Foreign Keys**: CASCADE deletes ensure data consistency
6. **Connection Pooling**: Configured to prevent connection exhaustion

## Performance Optimization

1. **Connection Pooling**: Default max 10 connections, configurable
2. **Index Strategy**: Indexes on frequently queried columns
3. **Query Optimization**: Use SQLx compile-time checked queries
4. **Write-Ahead Logging**: SQLite WAL mode for better concurrency
5. **Connection Timeouts**: 30-second connection timeout
6. **Idle Timeout**: 10-minute idle connection timeout

## Backup and Restore

### Backup Strategy
```bash
# SQLite backup
cp janus-hub.db janus-hub.db.backup

# Or using SQLite's online backup
sqlite3 janus-hub.db ".backup janus-hub.db.backup"
```

### Restore Strategy
```bash
# Restore from backup
cp janus-hub.db.backup janus-hub.db
```

### Backup Schedule
- **Daily**: Automated backups at 2 AM UTC
- **Weekly**: Full backup with retention for 4 weeks
- **Monthly**: Archive backup with retention for 12 months

## Testing

### Unit Tests
- Repository CRUD operations
- Migration up/down
- Health check functionality
- Connection pooling

### Integration Tests
- Full workflow testing
- Concurrent access patterns
- Performance benchmarks
- Failure scenarios

## Troubleshooting

### Common Issues

1. **Database Locked**: Increase connection pool size or enable WAL mode
2. **Migration Failed**: Check migration file syntax and rollback
3. **Slow Queries**: Review indexes and query patterns
4. **Connection Exhaustion**: Adjust pool configuration

### Debug Mode
Enable SQL query logging:
```rust
sqlx::query("SELECT 1")
    .execute(&pool)
    .await?;
```

## Future Enhancements

1. **Multi-tenancy**: Add `tenant_id` to all tables
2. **Full-text Search**: Add FTS5 virtual tables
3. **Data Partitioning**: Partition large tables by date
4. **Read Replicas**: Support for read-only replicas
5. **Connection Pooling**: Advanced pool configuration
6. **Query Optimization**: Automatic query analysis