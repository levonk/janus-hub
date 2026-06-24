# Streaming Support

Janus-Hub provides comprehensive streaming support for real-time AI responses using Server-Sent Events (SSE) and WebSocket protocols.

## Features

- **Server-Sent Events (SSE)**: Unidirectional streaming from server to client
- **WebSocket**: Bidirectional streaming for interactive AI interactions
- **Backpressure Handling**: Prevents memory issues under heavy load
- **Connection Lifecycle Management**: Graceful connect/disconnect handling
- **Error Handling & Reconnection**: Automatic reconnection with exponential backoff
- **Streaming Metrics**: Real-time monitoring of connection activity
- **Protocol Translation**: Integration with translation engine for API format conversion
- **Authentication & Authorization**: Secure streaming connections
- **Rate Limiting**: Prevents abuse with configurable limits
- **Connection Timeouts**: Configurable timeout handling

## Configuration

Streaming is configured via `config/streaming.yaml`:

```yaml
enabled: true

# Server-Sent Events (SSE) Configuration
sse:
  enabled: true
  keep_alive_interval: 15  # seconds
  retry_interval: 3000      # milliseconds
  cors_enabled: true

# WebSocket Configuration
websocket:
  enabled: true
  max_message_size: 1048576  # 1MB
  ping_interval: 30          # seconds
  ping_timeout: 60           # seconds
  subprotocols:
    - janus-hub-v1

# Backpressure Settings
backpressure:
  max_buffer_size: 10000
  high_water_mark: 7500
  low_water_mark: 2500
  backpressure_threshold: 0.8

# Timeout Settings
timeouts:
  connection_timeout: 300  # seconds (5 minutes)
  idle_timeout: 300       # seconds (5 minutes)
  write_timeout: 30       # seconds

# Connection Limits
limits:
  max_connections: 1000
  max_connections_per_ip: 10
  max_message_rate: 100  # messages per second
```

## API Endpoints

### SSE Endpoint

**Endpoint**: `GET /api/stream/sse`

**Description**: Server-Sent Events endpoint for unidirectional streaming.

**Example**:
```bash
curl -N http://localhost:3000/api/stream/sse
```

**Response Format**:
```
data: Message 0 from connection abc123

data: Message 1 from connection abc123

...
```

### WebSocket Endpoint

**Endpoint**: `GET /api/stream/websocket`

**Description**: WebSocket endpoint for bidirectional communication.

**Example**:
```javascript
const ws = new WebSocket('ws://localhost:3000/api/stream/websocket');

ws.onmessage = (event) => {
  const message = JSON.parse(event.data);
  console.log('Received:', message);
};

ws.send(JSON.stringify({
  type: 'ping',
  data: {}
}));
```

**Message Format**:
```json
{
  "type": "message_type",
  "data": {},
  "id": "optional_message_id"
}
```

### Metrics Endpoint

**Endpoint**: `GET /api/stream/metrics`

**Description**: Prometheus-formatted streaming metrics.

**Example**:
```bash
curl http://localhost:3000/api/stream/metrics
```

**Response Format**:
```
# HELP streaming_total_connections Total number of streaming connections
# TYPE streaming_total_connections counter
streaming_total_connections 42

# HELP streaming_active_connections Current number of active streaming connections
# TYPE streaming_active_connections gauge
streaming_active_connections 5

# HELP streaming_messages_sent_total Total number of messages sent
# TYPE streaming_messages_sent_total counter
streaming_messages_sent_total 1234

...
```

## Usage Examples

### SSE Client (JavaScript)

```javascript
const eventSource = new EventSource('http://localhost:3000/api/stream/sse');

eventSource.onmessage = (event) => {
  console.log('Received:', event.data);
};

eventSource.onerror = (error) => {
  console.error('SSE error:', error);
};

eventSource.addEventListener('error', (event) => {
  console.error('Server error:', event.data);
});
```

### WebSocket Client (Python)

```python
import asyncio
import websockets
import json

async def websocket_client():
    uri = "ws://localhost:3000/api/stream/websocket"
    async with websockets.connect(uri) as websocket:
        # Send a message
        message = {
            "type": "ping",
            "data": {}
        }
        await websocket.send(json.dumps(message))
        
        # Receive messages
        while True:
            response = await websocket.recv()
            data = json.loads(response)
            print(f"Received: {data}")

asyncio.run(websocket_client())
```

### Streaming State Management

```rust
use janus_proxy::handlers::StreamingState;
use janus_proxy::streaming::config::StreamingConfig;

let config = StreamingConfig::default();
let state = StreamingState::new(config);

// Access metrics
let total_connections = state.metrics.total_connections();
let active_connections = state.metrics.active_connections();

// Access connection manager
let connection_count = state.connection_manager.connection_count().await;
```

## Error Handling

Streaming errors are classified into three categories:

### Recoverable Errors
- Connection errors
- Timeout errors
- Network issues

### Client Errors
- Invalid messages
- Authentication failures
- Authorization failures
- Rate limit exceeded

### Server Errors
- Protocol errors
- Transformation errors
- Backpressure active
- Connection limit reached
- Configuration errors

## Reconnection Logic

The streaming system implements exponential backoff for reconnection:

- **Initial delay**: 1 second
- **Backoff multiplier**: 2.0
- **Maximum delay**: 30 seconds
- **Maximum attempts**: 5

## Metrics

The following metrics are available:

- `streaming_total_connections`: Total number of connections
- `streaming_active_connections`: Current active connections
- `streaming_messages_sent_total`: Total messages sent
- `streaming_messages_received_total`: Total messages received
- `streaming_bytes_sent_total`: Total bytes sent
- `streaming_bytes_received_total`: Total bytes received
- `streaming_errors_total`: Total errors
- `streaming_uptime_seconds`: Server uptime
- `streaming_messages_sent_per_second`: Send rate
- `streaming_messages_received_per_second`: Receive rate
- `streaming_error_rate`: Error rate

## Security

### Authentication

Streaming endpoints support API key authentication:

```yaml
authentication:
  require_auth: true
  api_key_header: "X-API-Key"
  allowed_api_keys:
    - "your-api-key-here"
```

### Rate Limiting

Rate limiting prevents abuse:

- **Default limit**: 100 messages per second
- **Per-IP limit**: 10 connections per IP
- **Global limit**: 1000 concurrent connections

## Testing

Run streaming tests:

```bash
# Unit tests
cargo test --package proxy --lib streaming

# Integration tests
cargo test --package proxy --test streaming_integration_test

# All tests
cargo test --package proxy
```

## Performance Considerations

1. **Backpressure**: Monitor backpressure metrics to prevent memory issues
2. **Connection Limits**: Adjust limits based on server capacity
3. **Rate Limiting**: Configure appropriate rate limits for your use case
4. **Timeouts**: Adjust timeouts based on expected response times
5. **Buffer Sizes**: Tune buffer sizes for optimal memory usage

## Troubleshooting

### High Memory Usage
- Check backpressure metrics
- Reduce `max_buffer_size` in configuration
- Monitor connection count

### Connection Drops
- Check timeout settings
- Verify network stability
- Review error logs

### Slow Streaming
- Check metrics for bottlenecks
- Verify rate limiting settings
- Monitor server resources

## Future Enhancements

- [ ] Protocol-specific streaming transformers
- [ ] Advanced authentication methods (JWT, OAuth)
- [ ] Connection pooling
- [ ] Message compression
- [ ] End-to-end encryption
- [ ] Multi-region streaming support
