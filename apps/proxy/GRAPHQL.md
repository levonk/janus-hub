# GraphQL API Documentation

## Overview

The Janus-Hub GraphQL API provides a unified interface for interacting with all platform features including tasks, resource registry (MCP tools and skills), events, users, notifications, and harness execution.

## GraphQL Endpoint

- **HTTP Endpoint**: `POST /graphql`
- **GraphQL Playground**: `GET /graphql/playground`
- **WebSocket Endpoint**: `WS /graphql` (for subscriptions)

## Authentication

GraphQL requests can include authentication context through the `Authorization` header. The authentication state is available in the GraphQL context for resolvers to enforce access control.

## Rate Limiting

The GraphQL API implements rate limiting to prevent abuse:
- **Default Limit**: 100 requests per minute per IP address
- **Rate Limit Exceeded**: Returns error with message "Rate limit exceeded. Please try again later."

## Query Complexity

To prevent expensive queries, the API limits query complexity:
- **Maximum Complexity**: 1000
- Queries exceeding this limit will be rejected

## Schema Structure

### Queries

#### Tasks
```graphql
query {
  tasks {
    id
    title
    description
    status
    createdAt
  }
  
  task(id: "1") {
    id
    title
    description
    status
    createdAt
  }
}
```

#### Resources (MCP Tools & Skills)
```graphql
query {
  mcpTools {
    id
    name
    description
    version
  }
  
  mcpTool(id: "1") {
    id
    name
    description
    version
  }
  
  skills {
    id
    name
    description
    version
  }
  
  skill(id: "1") {
    id
    name
    description
    version
  }
}
```

#### Events
```graphql
query {
  events {
    id
    eventType
    payload
    createdAt
  }
  
  event(id: "1") {
    id
    eventType
    payload
    createdAt
  }
}
```

#### Users
```graphql
query {
  users {
    id
    username
    email
    createdAt
  }
  
  user(id: "1") {
    id
    username
    email
    createdAt
  }
  
  me {
    id
    username
    email
    createdAt
  }
}
```

#### Notifications
```graphql
query {
  notifications {
    id
    title
    message
    read
    createdAt
  }
  
  notification(id: "1") {
    id
    title
    message
    read
    createdAt
  }
}
```

#### Harness Execution
```graphql
query {
  harnessExecutions {
    id
    status
    result
    startedAt
    completedAt
  }
  
  harnessExecution(id: "1") {
    id
    status
    result
    startedAt
    completedAt
  }
}
```

### Mutations

#### Tasks
```graphql
mutation {
  createTask(title: "New Task", description: "Task description") {
    id
    title
    description
    status
    createdAt
  }
  
  updateTask(id: "1", title: "Updated Title") {
    id
    title
    description
    status
    createdAt
  }
  
  deleteTask(id: "1")
}
```

#### Resources
```graphql
mutation {
  registerMcpTool(name: "tool-name", description: "Tool description") {
    id
    name
    description
    version
  }
  
  registerSkill(name: "skill-name", description: "Skill description") {
    id
    name
    description
    version
  }
}
```

#### Events
```graphql
mutation {
  createEvent(eventType: "TASK_CREATED", payload: "{\"taskId\": \"1\"}") {
    id
    eventType
    payload
    createdAt
  }
}
```

#### Users
```graphql
mutation {
  createUser(username: "newuser", email: "user@example.com") {
    id
    username
    email
    createdAt
  }
  
  updateUser(id: "1", username: "updated-username") {
    id
    username
    email
    createdAt
  }
}
```

#### Notifications
```graphql
mutation {
  markRead(id: "1") {
    id
    title
    message
    read
    createdAt
  }
  
  markAllRead {
    id
    title
    message
    read
    createdAt
  }
}
```

#### Harness Execution
```graphql
mutation {
  executeHarness(subroutine: "process-data", params: "{\"input\": \"data\"}") {
    id
    status
    result
    startedAt
    completedAt
  }
}
```

### Subscriptions

#### Task Updates
```graphql
subscription {
  taskUpdates {
    id
    status
  }
}
```

## Custom Scalar Types

### DateTime
Represents a date and time in ISO 8601 format (RFC 3339).

### Json
Represents arbitrary JSON data.

## Error Handling

GraphQL errors are returned in the standard GraphQL error format:

```json
{
  "data": null,
  "errors": [
    {
      "message": "Error message",
      "locations": [{"line": 2, "column": 3}],
      "path": ["field"]
    }
  ]
}
```

## Introspection

The GraphQL API supports introspection, allowing clients to query the schema:

```graphql
query {
  __schema {
    types {
      name
      kind
      description
      fields {
        name
        type {
          name
          kind
        }
      }
    }
  }
}
```

## Development

### Running Tests

```bash
cargo test --package janus-proxy --test graphql_integration_test
```

### GraphQL Playground

Access the GraphQL Playground at `http://localhost:8080/graphql/playground` when the server is running. This provides an interactive interface for exploring the schema and testing queries.

## Future Enhancements

- Federation support for microservices architecture
- Persisted queries for performance optimization
- Advanced authorization directives
- Real-time metrics and monitoring
- Query caching
- Batch query support
