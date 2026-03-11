# 🌐 Web Interface Documentation

The VMIPS Simulator v0.3.0 includes a powerful web interface that provides browser-based control, real-time visualization, and remote access to all simulator features.

## Quick Start

### Starting the Web Server

```bash
# Build with web feature
cargo build --features web

# Start web server on default port (8080)
cargo run --features web --bin vmips_rust web

# Start on custom port and host
cargo run --features web --bin vmips_rust web --port 3000 --host 0.0.0.0

# Access via browser
open http://localhost:8080
```

### Basic Web Interface

Once the server is running, navigate to `http://localhost:8080` to access:

- **Dashboard**: Real-time simulation status and controls
- **Pipeline View**: Interactive pipeline visualization
- **Cache View**: 3D cache hierarchy visualization
- **Performance**: Live performance metrics and charts
- **Debugger**: Web-based debugging interface
- **Multi-Core**: Multi-core simulation control and monitoring

## REST API

### Base URL
```
http://localhost:8080/api/v1/
```

### Authentication
```bash
# All API requests require session authentication
curl -X POST http://localhost:8080/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username": "user", "password": "password"}'

# Use returned session_id in subsequent requests
curl -H "Authorization: Bearer <session_id>" \
  http://localhost:8080/api/v1/simulator/status
```

### Simulator Control

#### Start/Stop Simulation
```bash
# Start simulation
curl -X POST http://localhost:8080/api/v1/simulator/start \
  -H "Authorization: Bearer <session_id>" \
  -H "Content-Type: application/json" \
  -d '{"mode": "functional", "max_cycles": 1000}'

# Stop simulation
curl -X POST http://localhost:8080/api/v1/simulator/stop \
  -H "Authorization: Bearer <session_id>"

# Pause simulation
curl -X POST http://localhost:8080/api/v1/simulator/pause \
  -H "Authorization: Bearer <session_id>"

# Resume simulation
curl -X POST http://localhost:8080/api/v1/simulator/resume \
  -H "Authorization: Bearer <session_id>"

# Reset simulation
curl -X POST http://localhost:8080/api/v1/simulator/reset \
  -H "Authorization: Bearer <session_id>"
```

#### Get Status
```bash
# Get simulation status
curl http://localhost:8080/api/v1/simulator/status \
  -H "Authorization: Bearer <session_id>"

# Response:
{
  "status": "running",
  "mode": "functional",
  "pc": "0x1000",
  "cycles": 150,
  "instructions": 120,
  "ipc": 0.8
}
```

#### Load Program
```bash
# Load program from file
curl -X POST http://localhost:8080/api/v1/simulator/load \
  -H "Authorization: Bearer <session_id>" \
  -H "Content-Type: application/json" \
  -d '{"file": "program.mips", "format": "assembly"}'

# Load ELF binary
curl -X POST http://localhost:8080/api/v1/simulator/load \
  -H "Authorization: Bearer <session_id>" \
  -H "Content-Type: application/json" \
  -d '{"file": "program.elf", "format": "elf"}'
```

### Debugger API

#### Breakpoint Management
```bash
# Set breakpoint
curl -X POST http://localhost:8080/api/v1/debugger/breakpoints \
  -H "Authorization: Bearer <session_id>" \
  -H "Content-Type: application/json" \
  -d '{"address": "0x1000", "condition": null, "temporary": false}'

# List breakpoints
curl http://localhost:8080/api/v1/debugger/breakpoints \
  -H "Authorization: Bearer <session_id>"

# Remove breakpoint
curl -X DELETE http://localhost:8080/api/v1/debugger/breakpoints/1 \
  -H "Authorization: Bearer <session_id>"

# Set conditional breakpoint
curl -X POST http://localhost:8080/api/v1/debugger/breakpoints \
  -H "Authorization: Bearer <session_id>" \
  -H "Content-Type: application/json" \
  -d '{
    "address": "0x1004",
    "condition": {
      "type": "register_equals",
      "register": "$t0",
      "value": 42
    }
  }'
```

#### Step Control
```bash
# Single step
curl -X POST http://localhost:8080/api/v1/debugger/step \
  -H "Authorization: Bearer <session_id>"

# Step over
curl -X POST http://localhost:8080/api/v1/debugger/step-over \
  -H "Authorization: Bearer <session_id>"

# Continue execution
curl -X POST http://localhost:8080/api/v1/debugger/continue \
  -H "Authorization: Bearer <session_id>"
```

#### State Inspection
```bash
# Get register state
curl http://localhost:8080/api/v1/debugger/registers \
  -H "Authorization: Bearer <session_id>"

# Get memory range
curl "http://localhost:8080/api/v1/debugger/memory?start=0x1000&end=0x1100" \
  -H "Authorization: Bearer <session_id>"

# Get performance counters
curl http://localhost:8080/api/v1/debugger/performance \
  -H "Authorization: Bearer <session_id>"
```

### Visualization API

#### Pipeline Visualization
```bash
# Get pipeline state
curl http://localhost:8080/api/v1/visualization/pipeline \
  -H "Authorization: Bearer <session_id>"

# Configure pipeline view
curl -X POST http://localhost:8080/api/v1/visualization/pipeline/config \
  -H "Authorization: Bearer <session_id>" \
  -H "Content-Type: application/json" \
  -d '{
    "view_mode": "horizontal",
    "show_instructions": true,
    "color_scheme": "default"
  }'

# Export pipeline visualization
curl http://localhost:8080/api/v1/visualization/pipeline/export?format=svg \
  -H "Authorization: Bearer <session_id>"
```

#### Cache Visualization
```bash
# Get cache state
curl http://localhost:8080/api/v1/visualization/cache \
  -H "Authorization: Bearer <session_id>"

# Configure cache view
curl -X POST http://localhost:8080/api/v1/visualization/cache/config \
  -H "Authorization: Bearer <session_id>" \
  -H "Content-Type: application/json" \
  -d '{
    "view_mode": "3d",
    "cache_level": "L1",
    "show_statistics": true
  }'
```

#### Performance Dashboard
```bash
# Get performance metrics
curl http://localhost:8080/api/v1/visualization/performance \
  -H "Authorization: Bearer <session_id>"

# Get historical data
curl "http://localhost:8080/api/v1/visualization/performance/history?metric=ipc&range=1h" \
  -H "Authorization: Bearer <session_id>"
```

### Multi-Core API

```bash
# Get multi-core status
curl http://localhost:8080/api/v1/multicore/status \
  -H "Authorization: Bearer <session_id>"

# Get core-specific state
curl http://localhost:8080/api/v1/multicore/cores/0 \
  -H "Authorization: Bearer <session_id>"

# Send inter-core message
curl -X POST http://localhost:8080/api/v1/multicore/message \
  -H "Authorization: Bearer <session_id>" \
  -H "Content-Type: application/json" \
  -d '{
    "from_core": 0,
    "to_core": 1,
    "message_type": "data_transfer",
    "data": "SGVsbG8gV29ybGQ="
  }'
```

## WebSocket API

### Connection
```javascript
// Connect to WebSocket
const ws = new WebSocket('ws://localhost:8080/ws');

// Authentication
ws.onopen = () => {
  ws.send(JSON.stringify({
    type: 'auth',
    session_id: '<session_id>'
  }));
};
```

### Real-Time Updates

#### Simulation Events
```javascript
// Listen for simulation events
ws.onmessage = (event) => {
  const message = JSON.parse(event.data);
  
  switch (message.type) {
    case 'simulation_update':
      updateSimulationState(message.data);
      break;
    case 'breakpoint_hit':
      handleBreakpointHit(message.data);
      break;
    case 'pipeline_update':
      updatePipelineVisualization(message.data);
      break;
    case 'performance_update':
      updatePerformanceMetrics(message.data);
      break;
  }
};
```

#### Send Commands
```javascript
// Send step command
ws.send(JSON.stringify({
  type: 'command',
  command: 'step',
  session_id: '<session_id>'
}));

// Set breakpoint
ws.send(JSON.stringify({
  type: 'command',
  command: 'set_breakpoint',
  data: {
    address: '0x1000',
    condition: null
  },
  session_id: '<session_id>'
}));
```

### Message Types

#### Incoming Messages
- `simulation_update`: Simulation state changes
- `debugger_event`: Debugger events (breakpoints, steps, etc.)
- `pipeline_update`: Pipeline state changes
- `cache_update`: Cache state changes
- `performance_update`: Performance metrics updates
- `multicore_event`: Multi-core simulation events
- `error`: Error messages

#### Outgoing Messages
- `command`: Execute debugger command
- `configure`: Change configuration
- `subscribe`: Subscribe to specific events
- `unsubscribe`: Unsubscribe from events

## Frontend Integration

### HTML Dashboard Example

```html
<!DOCTYPE html>
<html>
<head>
    <title>VMIPS Simulator Dashboard</title>
    <script src="https://cdn.jsdelivr.net/npm/chart.js"></script>
</head>
<body>
    <div id="controls">
        <button onclick="startSimulation()">Start</button>
        <button onclick="stopSimulation()">Stop</button>
        <button onclick="stepSimulation()">Step</button>
    </div>
    
    <div id="status">
        <h3>Status: <span id="sim-status">Stopped</span></h3>
        <p>PC: <span id="pc">0x0000</span></p>
        <p>Cycles: <span id="cycles">0</span></p>
        <p>IPC: <span id="ipc">0.0</span></p>
    </div>
    
    <div id="pipeline-view">
        <h3>Pipeline</h3>
        <div id="pipeline-stages"></div>
    </div>
    
    <div id="performance-chart">
        <canvas id="ipc-chart"></canvas>
    </div>

    <script>
        // WebSocket connection and event handling
        const ws = new WebSocket('ws://localhost:8080/ws');
        
        ws.onmessage = (event) => {
            const message = JSON.parse(event.data);
            handleMessage(message);
        };
        
        function handleMessage(message) {
            switch (message.type) {
                case 'simulation_update':
                    updateStatus(message.data);
                    break;
                case 'pipeline_update':
                    updatePipeline(message.data);
                    break;
                case 'performance_update':
                    updateChart(message.data);
                    break;
            }
        }
        
        async function startSimulation() {
            const response = await fetch('/api/v1/simulator/start', {
                method: 'POST',
                headers: {
                    'Authorization': `Bearer ${sessionId}`,
                    'Content-Type': 'application/json'
                },
                body: JSON.stringify({mode: 'timing', max_cycles: 1000})
            });
        }
    </script>
</body>
</html>
```

### React Integration Example

```javascript
import React, { useState, useEffect } from 'react';

function SimulatorDashboard() {
  const [status, setStatus] = useState('stopped');
  const [metrics, setMetrics] = useState({});
  const [ws, setWs] = useState(null);
  
  useEffect(() => {
    const websocket = new WebSocket('ws://localhost:8080/ws');
    
    websocket.onmessage = (event) => {
      const message = JSON.parse(event.data);
      handleWebSocketMessage(message);
    };
    
    setWs(websocket);
    
    return () => websocket.close();
  }, []);
  
  const handleWebSocketMessage = (message) => {
    switch (message.type) {
      case 'simulation_update':
        setStatus(message.data.status);
        break;
      case 'performance_update':
        setMetrics(message.data);
        break;
    }
  };
  
  const startSimulation = async () => {
    await fetch('/api/v1/simulator/start', {
      method: 'POST',
      headers: {
        'Authorization': `Bearer ${sessionId}`,
        'Content-Type': 'application/json'
      },
      body: JSON.stringify({mode: 'timing'})
    });
  };
  
  return (
    <div>
      <h2>VMIPS Simulator</h2>
      <div>Status: {status}</div>
      <div>IPC: {metrics.ipc || 0}</div>
      <button onClick={startSimulation}>Start</button>
    </div>
  );
}
```

## Configuration

### Server Configuration

```toml
# config.toml
[web]
host = "127.0.0.1"
port = 8080
max_connections = 100
session_timeout = 3600  # seconds
cors_origins = ["*"]

[api]
rate_limit = 100  # requests per minute
max_request_size = 1048576  # 1MB

[websocket]
max_clients = 50
message_queue_size = 1000
heartbeat_interval = 30  # seconds
```

### HTTPS Configuration

```bash
# Generate self-signed certificate for development
openssl req -x509 -newkey rsa:4096 -keyout key.pem -out cert.pem -days 365 -nodes

# Start with HTTPS
cargo run --features web --bin vmips_rust web --https --cert cert.pem --key key.pem
```

## Security

### Authentication
- Session-based authentication
- Configurable session timeout
- Rate limiting per session

### CORS
- Configurable CORS origins
- Secure defaults
- Environment-specific settings

### Input Validation
- All API inputs validated
- SQL injection prevention
- XSS protection

## Monitoring and Logging

### Health Check
```bash
curl http://localhost:8080/health
```

### Metrics Endpoint
```bash
curl http://localhost:8080/metrics
```

### Logging
- Structured JSON logs
- Configurable log levels
- Request/response logging
- Performance metrics

## Deployment

### Docker
```dockerfile
FROM rust:1.70

WORKDIR /app
COPY . .

RUN cargo build --release --features web

EXPOSE 8080

CMD ["./target/release/vmips_rust", "web", "--host", "0.0.0.0"]
```

### Production Deployment
```bash
# Build optimized release
cargo build --release --features web

# Start with production settings
./target/release/vmips_rust web \
  --host 0.0.0.0 \
  --port 8080 \
  --log-level info
```

## See Also

- [Getting Started Guide](getting-started.md)
- [Debugger Guide](debugger.md)
- [Visualization Documentation](visualization.md)
- [Multi-Core Guide](multicore.md)



Once the server is running, open **http://localhost:8080** in your web browser.

The dashboard consists of three main panels:

1.  **Control Panel & Code**:
    *   **Run**: Start continuous execution.
    *   **Pause**: Pause execution.
    *   **Step**: Execute a single instruction.
    *   **Reset**: Reset the simulator to the initial state.
    *   **Code Editor**: Write or paste MIPS assembly code here.
    *   **Load Program**: Load the code from the editor into the simulator.

2.  **Pipeline Visualization**:
    *   Displays the current state of the 5-stage pipeline (Fetch, Decode, Execute, Memory, Writeback).
    *   Shows active instructions and stalls.

3.  **Registers**:
    *   Real-time view of all general-purpose registers ($zero to $ra).
    *   Updates automatically as instructions are executed.

## API Documentation

The web interface primarily uses WebSockets for real-time communication.

### HTTP Endpoints

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/health` | GET | Health check. Returns `{"status": "ok"}`. |
| `/api/status` | GET | Returns simulator version and status. |
| `/ws` | GET | WebSocket connection endpoint. |

### WebSocket API

Connect to `ws://localhost:8080/ws` to send commands and receive updates.

#### Sending Commands

Send JSON messages with `type: "SimulatorCommand"`:

**Load Program:**
```json
{
  "type": "SimulatorCommand",
  "data": {
    "action": "LoadProgram",
    "program": "lw $t0, 0($zero)\nadd $t1, $t0, $t0",
    "format": "assembly"
  }
}
```

**Control Commands:**
```json
{ "type": "SimulatorCommand", "data": { "action": "Start" } }
{ "type": "SimulatorCommand", "data": { "action": "Pause" } }
{ "type": "SimulatorCommand", "data": { "action": "Step" } }
{ "type": "SimulatorCommand", "data": { "action": "Reset" } }
```

#### Receiving Updates

The server broadcasts events with `type: "Event"`:

**State Update:**
```json
{
  "type": "Event",
  "data": {
    "event": {
      "type": "SimulatorStateUpdate",
      "timestamp": "...",
      "data": {
        "status": "paused",
        "pc": 4100,
        "registers": { "$t0": 10, "$t1": 20 }
      }
    }
  }
}
```

## Architecture

The web interface is built using:
-   **Backend**: Rust (`warp` framework) handling WebSocket connections.
-   **Frontend**: Embedded HTML/CSS/JS (Single Page Application).
-   **Communication**: Real-time WebSocket stream for low-latency updates.