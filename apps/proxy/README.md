# Janus-Hub Proxy Service

The HTTP proxy server for the Janus-Hub AI Operations Platform with protocol translation capabilities.

## Features

- **Axum Web Server**: High-performance async HTTP server built on Tokio
- **Request/Response Interception**: Middleware for capturing and transforming HTTP traffic
- **Health Check Endpoint**: `/health` endpoint for service monitoring
- **Metrics Endpoint**: `/metrics` endpoint with Prometheus-formatted metrics
- **CORS Support**: Configurable Cross-Origin Resource Sharing
- **Request Timeout**: Configurable timeout handling
- **Configuration Management**: YAML-based configuration for upstream endpoints and routing
- **Error Handling**: Structured error responses with appropriate HTTP status codes
- **Logging Integration**: Request/response logging with tracing
- **Request ID Generation**: Unique request IDs for distributed tracing

## Configuration

The proxy service is configured via `config/proxy.yaml`:

```yaml
server:
  host: "0.0.0.0"
  port: 8080
  timeout_seconds: 30

upstream:
  endpoints:
    - name: "example-ai-provider"
      url: "https://api.example-ai-provider.com"
      enabled: true
  default_endpoint: "example-ai-provider"

logging:
  level: "info"
  format: "json"
```

### Configuration Fields

- **server.host**: The host address to bind to (default: "0.0.0.0")
- **server.port**: The port to listen on (default: 8080)
- **server.timeout_seconds**: Request timeout in seconds (default: 30)
- **upstream.endpoints**: List of upstream AI provider endpoints
- **upstream.default_endpoint**: Default upstream endpoint to use
- **logging.level**: Log level (debug, info, warn, error)
- **logging.format**: Log format (json, text)

## Running the Service

### Development

```bash
cd /Users/micro/p/gh/levonk/janus-hub
cargo run --package janus-proxy
```

### Production

```bash
cargo build --release --package janus-proxy
./target/release/janus-proxy
```

## Endpoints

### GET /
Root endpoint returning service description.

### GET /health
Health check endpoint returning service status and version.

**Response:**
```json
{
  "status": "healthy",
  "service": "janus-proxy",
  "version": "0.1.0",
  "timestamp": 1234567890
}
```

### GET /metrics
Prometheus-formatted metrics endpoint.

**Response:**
```
# HELP janus_proxy_total_requests Total number of requests
# TYPE janus_proxy_total_requests counter
janus_proxy_total_requests 0

# HELP janus_proxy_successful_requests Number of successful requests
# TYPE janus_proxy_successful_requests counter
janus_proxy_successful_requests 0

# HELP janus_proxy_failed_requests Number of failed requests
# TYPE janus_proxy_failed_requests counter
janus_proxy_failed_requests 0

# HELP janus_proxy_avg_latency_ms Average request latency in milliseconds
# TYPE janus_proxy_avg_latency_ms gauge
janus_proxy_avg_latency_ms 0
```

### GET/POST/PUT/DELETE/PATCH /proxy
Proxy endpoint for AI inference requests (to be implemented with streaming support).

### GET /graphql
GraphQL Playground (to be implemented with async-graphql).

### POST /graphql
GraphQL API endpoint (to be implemented with async-graphql).

## Testing

Run integration tests:

```bash
cargo test --package janus-proxy
```

## Architecture

### Middleware Stack

1. **Timeout Layer**: Request timeout handling
2. **CORS Layer**: Cross-Origin Resource Sharing
3. **Request Interceptor**: Request ID generation and logging
4. **Response Interceptor**: Response logging and metrics

### Key Components

- **`src/main.rs`**: Application entry point and server startup
- **`src/lib.rs`**: Library exports and route definitions
- **`src/config.rs`**: Configuration management
- **`src/middleware/`**: Request/response interception middleware
- **`src/handlers/`**: Endpoint handlers (health, metrics)
- **`src/error.rs`**: Error types and handling
- **`src/transform.rs`**: Body transformation utilities

## Deployment

### Environment Variables

The service can be configured via environment variables by modifying the configuration loading logic:

- `JANUS_PROXY_HOST`: Override server host
- `JANUS_PROXY_PORT`: Override server port
- `JANUS_PROXY_TIMEOUT`: Override timeout seconds
- `JANUS_PROXY_LOG_LEVEL`: Override log level

### Docker Deployment

```dockerfile
FROM rust:1.70 as builder
WORKDIR /app
COPY . .
RUN cargo build --release --package janus-proxy

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/janus-proxy /usr/local/bin/
COPY config/proxy.yaml /etc/janus-hub/proxy.yaml
EXPOSE 8080
CMD ["janus-proxy"]
```

### Kubernetes Deployment

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: janus-proxy
spec:
  replicas: 3
  selector:
    matchLabels:
      app: janus-proxy
  template:
    metadata:
      labels:
        app: janus-proxy
    spec:
      containers:
      - name: janus-proxy
        image: janus-proxy:latest
        ports:
        - containerPort: 8080
        volumeMounts:
        - name: config
          mountPath: /etc/janus-hub
      volumes:
      - name: config
        configMap:
          name: janus-proxy-config
```

## Monitoring

### Health Checks

Monitor the `/health` endpoint for service availability:

```bash
curl http://localhost:8080/health
```

### Metrics

Collect metrics from `/metrics` endpoint for Prometheus monitoring:

```bash
curl http://localhost:8080/metrics
```

### Logging

Logs are output to stdout in JSON format for containerized environments. Configure log level via `config/proxy.yaml`.

## Security Considerations

- **CORS**: Currently configured to allow all origins. Restrict in production.
- **Timeout**: Default 30-second timeout prevents hanging requests.
- **Error Responses**: Internal errors don't leak sensitive information.
- **Request Logging**: Headers are logged; ensure no sensitive data in headers.

## Future Enhancements

- [ ] Streaming support for SSE/WebSocket
- [ ] Protocol translation engine
- [ ] Authentication and authorization
- [ ] Rate limiting
- [ ] Circuit breaker pattern
- [ ] Request/response transformation plugins
- [ ] Upstream health checking
- [ ] Load balancing across upstream endpoints
