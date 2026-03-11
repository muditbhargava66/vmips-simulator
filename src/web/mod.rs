// # Web Server Infrastructure
// HTTP REST API and WebSocket support for the VMIPS simulator web interface.

// #[cfg(feature = "web")]
// pub mod server;
#[cfg(feature = "web")]
pub mod websocket;
// #[cfg(feature = "web")]
// pub mod handlers;

#[cfg(feature = "web")]
use crate::timing_simulator::config::{CacheConfig, PipelineConfig};
#[cfg(feature = "web")]
use crate::TimingSimulator;
#[cfg(feature = "web")]
use serde::{Deserialize, Serialize};
#[cfg(feature = "web")]
use std::collections::HashMap;
#[cfg(feature = "web")]
use std::sync::{Arc, Mutex};
#[cfg(feature = "web")]
use tokio::sync::broadcast;

// #[cfg(feature = "web")]
// pub use server::WebServer;
// #[cfg(feature = "web")]
// pub use api::{ApiRouter, ApiResponse, ApiError};
#[cfg(feature = "web")]
pub use websocket::{WebSocketEvent, WebSocketManager, WebSocketMessage};

#[cfg(feature = "web")]
/// Main web server implementation
pub struct WebServer {
    /// Server configuration
    pub config: WebServerConfig,
    /// Application state
    pub app_state: AppState,
}

#[cfg(feature = "web")]
impl WebServer {
    /// Create a new web server instance
    pub fn new(host: String, port: u16) -> Self {
        let config = WebServerConfig {
            host,
            port,
            ..WebServerConfig::default()
        };
        let app_state = AppState::new(config.clone());

        Self { config, app_state }
    }

    /// Start the web server
    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        use warp::Filter;

        // Clone app_state to move into routes
        let app_state = self.app_state.clone();

        // CORS configuration
        let cors = warp::cors()
            .allow_any_origin()
            .allow_headers(vec!["content-type"])
            .allow_methods(vec!["GET", "POST", "DELETE", "PUT"]);

        // Root HTML page
        let index = warp::path::end()
            .and(warp::get())
            .map(|| warp::reply::html(get_index_html()));

        // Health check endpoint
        let health = warp::path("health")
            .and(warp::get())
            .map(|| warp::reply::json(&serde_json::json!({"status": "ok"})));

        // API status endpoint
        let status = warp::path("api")
            .and(warp::path("status"))
            .and(warp::get())
            .map(|| {
                warp::reply::json(&serde_json::json!({
                    "simulator": "VMIPS Rust",
                    "version": "0.3.0",
                    "status": "running"
                }))
            });

        // WebSocket endpoint
        let websocket = warp::path("ws")
            .and(warp::ws())
            .and(warp::any().map(move || app_state.clone()))
            .map(|ws: warp::ws::Ws, app_state: AppState| {
                ws.on_upgrade(move |socket| handle_websocket(socket, app_state))
            });

        // Combine all routes
        let routes = index
            .or(health)
            .or(status)
            .or(websocket)
            .with(cors)
            .with(warp::log("vmips_web"));

        let address: std::net::SocketAddr =
            format!("{}:{}", self.config.host, self.config.port).parse()?;

        println!("VMIPS Web Server starting on http://{}", address);
        println!("Available endpoints:");
        println!("  GET  /health - Health check");
        println!("  GET  /api/status - API status");
        println!("  WS   /ws - WebSocket connection");

        warp::serve(routes).run(address).await;

        Ok(())
    }
}

#[cfg(feature = "web")]
/// Handle WebSocket connections
async fn handle_websocket(websocket: warp::ws::WebSocket, app_state: AppState) {
    use futures_util::{SinkExt, StreamExt};
    use tokio::sync::mpsc;

    let (mut ws_tx, mut ws_rx) = websocket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<crate::web::websocket::WebSocketMessage>();

    // Register client
    let client_id = match app_state.websocket_manager.add_connection(None, tx).await {
        Ok(id) => id,
        Err(e) => {
            println!("Failed to accept WebSocket connection: {}", e);
            return;
        },
    };

    // Handle outgoing messages
    let tx_task = tokio::spawn(async move {
        while let Some(message) = rx.recv().await {
            if let Ok(text) = serde_json::to_string(&message) {
                if ws_tx.send(warp::ws::Message::text(text)).await.is_err() {
                    break;
                }
            }
        }
    });

    // Handle incoming messages
    let manager = app_state.websocket_manager.clone();
    let client_id_clone = client_id.clone();

    let rx_task = tokio::spawn(async move {
        while let Some(result) = ws_rx.next().await {
            match result {
                Ok(msg) => {
                    if msg.is_text() {
                        if let Ok(text) = msg.to_str() {
                            if let Ok(message) = serde_json::from_str::<
                                crate::web::websocket::WebSocketMessage,
                            >(text)
                            {
                                let _ = manager.handle_message(&client_id_clone, message).await;
                            }
                        }
                    }
                },
                Err(e) => {
                    println!("WebSocket error: {}", e);
                    break;
                },
            }
        }
    });

    // Wait for either task to complete
    tokio::select! {
        _ = tx_task => {},
        _ = rx_task => {},
    }

    // Cleanup
    app_state
        .websocket_manager
        .remove_connection(&client_id)
        .await;
}
// #[cfg(feature = "web")]
// pub use handlers::*;

#[cfg(feature = "web")]
/// Web server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebServerConfig {
    /// Server listening address
    pub host: String,
    /// Server listening port
    pub port: u16,
    /// Enable CORS
    pub enable_cors: bool,
    /// Static file serving directory
    pub static_dir: Option<String>,
    /// Maximum WebSocket connections
    pub max_websocket_connections: usize,
    /// WebSocket ping interval
    pub websocket_ping_interval: std::time::Duration,
    /// API rate limiting
    pub rate_limit: RateLimitConfig,
    /// Authentication settings
    pub auth: AuthConfig,
}

#[cfg(feature = "web")]
/// Rate limiting configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitConfig {
    /// Requests per minute
    pub requests_per_minute: u32,
    /// Enable rate limiting
    pub enabled: bool,
}

#[cfg(feature = "web")]
/// Authentication configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    /// Enable authentication
    pub enabled: bool,
    /// JWT secret key
    pub jwt_secret: Option<String>,
    /// Session timeout
    pub session_timeout: std::time::Duration,
}

#[cfg(feature = "web")]
/// Session information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub user_id: Option<String>,
    pub created_at: std::time::SystemTime,
    pub last_activity: std::time::SystemTime,
    pub active_simulation: Option<String>,
    pub permissions: Vec<String>,
}

#[cfg(feature = "web")]
/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    /// Active sessions
    pub sessions: Arc<Mutex<HashMap<String, Session>>>,
    /// WebSocket manager
    pub websocket_manager: Arc<crate::web::websocket::WebSocketManager>,
    /// Broadcast channel for events
    pub event_sender: broadcast::Sender<WebSocketEvent>,
    /// Simulator state reference
    pub simulator_state: Arc<Mutex<SimulatorStateWrapper>>,
    /// Actual Simulator Instance
    pub simulator: Arc<Mutex<TimingSimulator>>,
    /// Configuration
    pub config: WebServerConfig,
}

#[cfg(feature = "web")]
/// Wrapper for simulator state
#[derive(Debug, Default)]
pub struct SimulatorStateWrapper {
    /// Current program counter
    pub pc: u32,
    /// Register values
    pub registers: HashMap<String, u32>,
    /// Memory contents (limited for web transfer)
    pub memory_sample: HashMap<u32, u32>,
    /// Pipeline state
    pub pipeline_stages: Vec<String>,
    /// Performance metrics
    #[cfg(feature = "visualization")]
    pub performance: crate::visualization::performance_viewer::PerformanceMetrics,
    /// Performance metrics (placeholder when visualization disabled)
    #[cfg(not(feature = "visualization"))]
    pub performance: String,
    /// Simulation status
    pub status: SimulationStatus,
}

#[cfg(feature = "web")]
/// Simulation status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SimulationStatus {
    Stopped,
    Running,
    Paused,
    Debugging,
    Error(String),
}

#[cfg(feature = "web")]
impl Default for WebServerConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 8080,
            enable_cors: true,
            static_dir: Some("web/static".to_string()),
            max_websocket_connections: 100,
            websocket_ping_interval: std::time::Duration::from_secs(30),
            rate_limit: RateLimitConfig {
                requests_per_minute: 60,
                enabled: true,
            },
            auth: AuthConfig {
                enabled: false,
                jwt_secret: None,
                session_timeout: std::time::Duration::from_secs(24 * 60 * 60), // 24 hours
            },
        }
    }
}

#[cfg(feature = "web")]
impl AppState {
    /// Create new application state
    pub fn new(config: WebServerConfig) -> Self {
        let (event_sender, _) = broadcast::channel(1000);

        let simulator = Arc::new(Mutex::new(TimingSimulator::new(
            PipelineConfig::default(),
            CacheConfig::default(),
            CacheConfig::default(),
            1024 * 1024, // 1MB memory
        )));
        let simulator_state = Arc::new(Mutex::new(SimulatorStateWrapper::default()));

        // Create WebSocket manager
        let websocket_manager = Arc::new(crate::web::websocket::WebSocketManager::new(
            crate::web::websocket::WebSocketConfig {
                max_connections: config.max_websocket_connections,
                ping_interval: config.websocket_ping_interval,
                connection_timeout: std::time::Duration::from_secs(60),
                max_message_size: 1024 * 1024,
            },
            event_sender.clone(),
            simulator.clone(),
            simulator_state.clone(),
        ));

        // Load initial example program so simulator is ready to execute immediately
        {
            let mut sim = simulator.lock().unwrap();

            // Example program: lw/add/sw sequence
            sim.memory.write_word(0x0, 0x8C080100); // lw $t0, 0x100($zero)
            sim.memory.write_word(0x4, 0x8C090104); // lw $t1, 0x104($zero)
            sim.memory.write_word(0x8, 0x01095020); // add $t2, $t0, $t1
            sim.memory.write_word(0xC, 0xAC0A0108); // sw $t2, 0x108($zero)

            // Initialize data memory
            sim.memory.write_word(0x100, 10);
            sim.memory.write_word(0x104, 20);

            // Reset PC to start
            sim.pc = 0;
        }

        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
            websocket_manager,
            event_sender,
            simulator_state,
            simulator,
            config,
        }
    }

    /// Create a new session
    pub fn create_session(&self, user_id: Option<String>) -> String {
        let session_id = uuid::Uuid::new_v4().to_string();
        let session = Session {
            id: session_id.clone(),
            user_id,
            created_at: std::time::SystemTime::now(),
            last_activity: std::time::SystemTime::now(),
            active_simulation: None,
            permissions: vec!["read".to_string(), "write".to_string()],
        };

        let mut sessions = self.sessions.lock().unwrap();
        sessions.insert(session_id.clone(), session);

        session_id
    }

    /// Get session by ID
    pub fn get_session(&self, session_id: &str) -> Option<Session> {
        let sessions = self.sessions.lock().unwrap();
        sessions.get(session_id).cloned()
    }

    /// Update session activity
    pub fn update_session_activity(&self, session_id: &str) {
        let mut sessions = self.sessions.lock().unwrap();
        if let Some(session) = sessions.get_mut(session_id) {
            session.last_activity = std::time::SystemTime::now();
        }
    }

    /// Clean up expired sessions
    pub fn cleanup_expired_sessions(&self) {
        let mut sessions = self.sessions.lock().unwrap();
        let now = std::time::SystemTime::now();
        let timeout = self.config.auth.session_timeout;

        sessions.retain(|_, session| {
            now.duration_since(session.last_activity)
                .unwrap_or_default()
                < timeout
        });
    }

    /// Broadcast event to all WebSocket clients
    pub fn broadcast_event(&self, event: WebSocketEvent) {
        let _ = self.event_sender.send(event);
    }

    /// Update simulator state
    pub fn update_simulator_state<F>(&self, updater: F)
    where
        F: FnOnce(&mut SimulatorStateWrapper),
    {
        let mut state = self.simulator_state.lock().unwrap();
        updater(&mut *state);

        // Broadcast state update
        self.broadcast_event(WebSocketEvent::SimulatorStateUpdate {
            timestamp: std::time::SystemTime::now(),
            data: serde_json::json!({
                "pc": state.pc,
                "status": state.status,
                "performance": state.performance
            }),
        });
    }

    /// Get current simulator state
    pub fn get_simulator_state(&self) -> SimulatorStateWrapper {
        let state = self.simulator_state.lock().unwrap();
        state.clone()
    }
}

#[cfg(feature = "web")]
impl Clone for SimulatorStateWrapper {
    fn clone(&self) -> Self {
        Self {
            pc: self.pc,
            registers: self.registers.clone(),
            memory_sample: self.memory_sample.clone(),
            pipeline_stages: self.pipeline_stages.clone(),
            performance: self.performance.clone(),
            status: self.status.clone(),
        }
    }
}

#[cfg(feature = "web")]
impl Default for SimulationStatus {
    fn default() -> Self {
        SimulationStatus::Stopped
    }
}

// Re-export common types for non-web builds
#[cfg(not(feature = "web"))]
pub struct WebServerConfig;

#[cfg(not(feature = "web"))]
impl Default for WebServerConfig {
    fn default() -> Self {
        Self
    }
}

#[cfg(test)]
#[cfg(feature = "web")]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_app_state_creation() {
        let config = WebServerConfig::default();
        let state = AppState::new(config);

        assert_eq!(state.sessions.lock().unwrap().len(), 0);
        assert_eq!(state.websocket_manager.get_connection_count().await, 0);
    }

    #[test]
    fn test_session_management() {
        let config = WebServerConfig::default();
        let state = AppState::new(config);

        let session_id = state.create_session(Some("test_user".to_string()));
        assert!(!session_id.is_empty());

        let session = state.get_session(&session_id);
        assert!(session.is_some());
        assert_eq!(session.unwrap().user_id, Some("test_user".to_string()));
    }

    #[test]
    fn test_simulator_state_update() {
        let config = WebServerConfig::default();
        let state = AppState::new(config);

        state.update_simulator_state(|sim_state| {
            sim_state.pc = 0x1000;
            sim_state.status = SimulationStatus::Running;
        });

        let current_state = state.get_simulator_state();
        assert_eq!(current_state.pc, 0x1000);
        assert!(matches!(current_state.status, SimulationStatus::Running));
    }

    #[test]
    fn test_session_cleanup() {
        let mut config = WebServerConfig::default();
        config.auth.session_timeout = std::time::Duration::from_millis(1);
        let state = AppState::new(config);

        let session_id = state.create_session(None);
        assert!(state.get_session(&session_id).is_some());

        // Wait for timeout
        std::thread::sleep(std::time::Duration::from_millis(10));

        state.cleanup_expired_sessions();
        assert!(state.get_session(&session_id).is_none());
    }
}

#[cfg(feature = "web")]
/// Generate the main HTML page for the web interface
fn get_index_html() -> String {
    r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>VMIPS Simulator Dashboard</title>
    <style>
        :root {
            --bg-dark: #1a202c;
            --bg-panel: #2d3748;
            --text-primary: #e2e8f0;
            --text-secondary: #a0aec0;
            --accent: #4299e1;
            --accent-hover: #3182ce;
            --success: #48bb78;
            --danger: #f56565;
            --warning: #ed8936;
        }
        body {
            font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
            background-color: var(--bg-dark);
            color: var(--text-primary);
            margin: 0;
            padding: 0;
            height: 100vh;
            display: flex;
            flex-direction: column;
        }
        header {
            background-color: var(--bg-panel);
            padding: 1rem 2rem;
            display: flex;
            justify-content: space-between;
            align-items: center;
            box-shadow: 0 2px 4px rgba(0,0,0,0.2);
        }
        h1 { margin: 0; font-size: 1.5rem; color: var(--accent); }
        .status-badge {
            padding: 0.25rem 0.75rem;
            border-radius: 9999px;
            font-size: 0.875rem;
            font-weight: 600;
        }
        .status-connected { background-color: rgba(72, 187, 120, 0.2); color: var(--success); }
        .status-disconnected { background-color: rgba(245, 101, 101, 0.2); color: var(--danger); }
        
        .dashboard {
            display: grid;
            grid-template-columns: 300px 1fr 350px;
            grid-template-rows: auto 1fr;
            gap: 1rem;
            padding: 1rem;
            flex: 1;
            overflow: hidden;
        }
        
        .panel {
            background-color: var(--bg-panel);
            border-radius: 0.5rem;
            padding: 1rem;
            display: flex;
            flex-direction: column;
            overflow: hidden;
        }
        
        .panel-header {
            display: flex;
            justify-content: space-between;
            align-items: center;
            margin-bottom: 1rem;
            border-bottom: 1px solid rgba(255,255,255,0.1);
            padding-bottom: 0.5rem;
        }
        .panel-title { font-weight: 600; color: var(--text-secondary); }
        
        /* Controls */
        .controls-grid {
            display: grid;
            grid-template-columns: repeat(2, 1fr);
            gap: 0.5rem;
        }
        .btn {
            padding: 0.5rem;
            border: none;
            border-radius: 0.25rem;
            cursor: pointer;
            font-weight: 600;
            transition: background 0.2s;
        }
        .btn-primary { background-color: var(--accent); color: white; }
        .btn-primary:hover { background-color: var(--accent-hover); }
        .btn-success { background-color: var(--success); color: white; }
        .btn-danger { background-color: var(--danger); color: white; }
        .btn-warning { background-color: var(--warning); color: white; }
        
        /* Code Editor */
        #codeEditor {
            flex: 1;
            background-color: #1a1a1a;
            color: #d4d4d4;
            border: 1px solid #4a5568;
            border-radius: 0.25rem;
            padding: 0.5rem;
            font-family: 'Courier New', monospace;
            resize: none;
            margin-bottom: 0.5rem;
        }
        
        /* Registers */
        .register-grid {
            display: grid;
            grid-template-columns: repeat(2, 1fr);
            gap: 0.5rem;
            overflow-y: auto;
        }
        .reg-item {
            display: flex;
            justify-content: space-between;
            padding: 0.25rem 0.5rem;
            background-color: rgba(255,255,255,0.05);
            border-radius: 0.25rem;
            font-family: monospace;
        }
        .reg-name { color: var(--accent); }
        .reg-val { color: var(--success); }
        
        /* Visualization */
        .viz-container {
            flex: 1;
            background-color: #fff;
            border-radius: 0.25rem;
            overflow: auto;
            display: flex;
            justify-content: center;
            align-items: center;
        }
        
        /* Logs */
        #logOutput {
            height: 150px;
            background-color: #1a1a1a;
            color: #a0aec0;
            font-family: monospace;
            padding: 0.5rem;
            overflow-y: auto;
            font-size: 0.875rem;
            border-top: 1px solid #4a5568;
        }
    </style>
</head>
<body>
    <header>
        <h1>VMIPS Simulator</h1>
        <div id="connectionStatus" class="status-badge status-disconnected">Disconnected</div>
    </header>
    
    <div class="dashboard">
        <!-- Left Column: Controls & Code -->
        <div class="panel" style="grid-row: span 2;">
            <div class="panel-header">
                <span class="panel-title">Control Panel</span>
            </div>
            <div class="controls-grid" style="margin-bottom: 1rem;">
                <button class="btn btn-success" onclick="sendCommand('Start')">▶ Run</button>
                <button class="btn btn-warning" onclick="sendCommand('Pause')">⏸ Pause</button>
                <button class="btn btn-primary" onclick="sendCommand('Step')">⤵ Step</button>
                <button class="btn btn-danger" onclick="sendCommand('Reset')">↺ Reset</button>
            </div>
            
            <div class="panel-header">
                <span class="panel-title">Program Code</span>
            </div>
            <textarea id="codeEditor" spellcheck="false">
# Example Program
lw $t0, 0($zero)
lw $t1, 4($zero)
add $t2, $t0, $t1
sw $t2, 8($zero)
            </textarea>
            <button class="btn btn-primary" onclick="loadProgram()">Load Program</button>
        </div>
        
        <!-- Middle Column: Visualization -->
        <div class="panel" style="grid-row: span 2; display: flex; flex-direction: column;">
            <div class="panel-header">
                <span class="panel-title">Pipeline Visualization</span>
                <span id="cycleCount" class="status-badge" style="background: #4a5568;">Cycle: 0</span>
            </div>
            <div id="pipelineViz" class="viz-container" style="min-height: 150px; margin-bottom: 1rem;">
                <div style="color: #333;">Waiting for simulation...</div>
            </div>
            
            <div class="panel-header">
                <span class="panel-title">L1 Data Cache Heatmap</span>
            </div>
            <div id="heatmapViz" class="viz-container" style="flex: 1; display: grid; grid-template-columns: repeat(8, 1fr); gap: 2px; padding: 5px; align-content: start;">
                <!-- Heatmap cells will be generated here -->
            </div>

            <div id="logOutput"></div>
        </div>
        
        <!-- Right Column: Registers -->
        <div class="panel" style="grid-row: span 2;">
            <div class="panel-header">
                <span class="panel-title">Registers</span>
                <span id="pcValue" class="status-badge" style="background: #4a5568;">PC: 0x00000000</span>
            </div>
            <div id="registerList" class="register-grid">
                <!-- Registers will be populated here -->
            </div>
        </div>
    </div>

    <script>
        let ws;
        const statusEl = document.getElementById('connectionStatus');
        const logEl = document.getElementById('logOutput');
        
        function log(msg) {
            const div = document.createElement('div');
            div.textContent = `> ${msg}`;
            logEl.appendChild(div);
            logEl.scrollTop = logEl.scrollHeight;
        }

        function connect() {
            const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
            ws = new WebSocket(`${protocol}//${window.location.host}/ws`);
            
            ws.onopen = () => {
                statusEl.textContent = 'Connected';
                statusEl.className = 'status-badge status-connected';
                log('Connected to server');
            };
            
            ws.onclose = () => {
                statusEl.textContent = 'Disconnected';
                statusEl.className = 'status-badge status-disconnected';
                log('Disconnected');
                setTimeout(connect, 3000);
            };
            
            ws.onmessage = (event) => {
                try {
                    const msg = JSON.parse(event.data);
                    handleMessage(msg);
                } catch (e) {
                    console.error(e);
                }
            };
        }
        
        function sendCommand(action, data = {}) {
            if (ws && ws.readyState === WebSocket.OPEN) {
                ws.send(JSON.stringify({
                    type: 'SimulatorCommand',
                    data: { action, ...data }
                }));
            }
        }
        
        function loadProgram() {
            const code = document.getElementById('codeEditor').value;
            // Convert code to hex/binary format if needed, or send as raw text
            // For now, assuming server can handle raw assembly or we send a dummy load command
            sendCommand('LoadProgram', { program: code, format: 'assembly' });
            log('Sent LoadProgram command');
        }
        
        function handleMessage(msg) {
            if (msg.type === 'Event' && msg.data.event) {
                const event = msg.data.event;
                if (event.type === 'SimulatorStateUpdate') {
                    updateState(event.data);
                } else if (event.type === 'PipelineUpdate') {
                    // Handle pipeline update
                }
            }
        }
        
        function updateState(data) {
            document.getElementById('pcValue').textContent = `PC: 0x${data.pc.toString(16).padStart(8, '0')}`;
            
            // Update Registers
            if (data.registers) {
                const grid = document.getElementById('registerList');
                grid.innerHTML = '';
                // Sort registers by index (simplified logic)
                const sortedRegs = Object.entries(data.registers).sort((a, b) => {
                    const idxA = parseInt(a[0].replace('$', ''));
                    const idxB = parseInt(b[0].replace('$', ''));
                    return idxA - idxB;
                });
                
                for (const [reg, val] of sortedRegs) {
                    const div = document.createElement('div');
                    div.className = 'reg-item';
                    div.innerHTML = `<span class="reg-name">${reg}</span><span class="reg-val">0x${val.toString(16).padStart(8, '0')}</span>`;
                    grid.appendChild(div);
                }
            }
            
            // Update Pipeline
            if (data.pipeline) {
                const viz = document.getElementById('pipelineViz');
                viz.innerHTML = '';
                viz.style.display = 'flex';
                viz.style.flexDirection = 'column';
                viz.style.alignItems = 'flex-start';
                viz.style.padding = '10px';
                viz.style.color = '#333';
                viz.style.fontFamily = 'monospace';
                
                data.pipeline.forEach((stage, idx) => {
                    const div = document.createElement('div');
                    div.textContent = `Stage ${idx}: ${stage}`;
                    viz.appendChild(div);
                });
            }

            // Update Heatmap
            if (data.heatmap) {
                const hm = document.getElementById('heatmapViz');
                hm.innerHTML = '';
                
                // Find max heat for normalization
                let maxHeat = 0;
                for (const val of Object.values(data.heatmap)) {
                    if (val > maxHeat) maxHeat = val;
                }
                
                // Render cells
                // Assuming 64 sets for now, or use keys
                const sets = Object.keys(data.heatmap).length;
                for (let i = 0; i < sets; i++) {
                    const heat = data.heatmap[i] || 0;
                    const intensity = maxHeat > 0 ? heat / maxHeat : 0;
                    
                    const cell = document.createElement('div');
                    cell.title = `Set ${i}: ${heat} accesses`;
                    cell.style.backgroundColor = `rgba(255, 99, 71, ${0.2 + intensity * 0.8})`; // Red scale
                    cell.style.border = '1px solid #333';
                    cell.style.borderRadius = '2px';
                    cell.style.height = '20px';
                    hm.appendChild(cell);
                }
            }
        }
        
        // Initialize
        connect();
        
        // Populate dummy registers for initial view
        const regs = ['zero', 'at', 'v0', 'v1', 'a0', 'a1', 'a2', 'a3', 't0', 't1', 't2', 't3', 't4', 't5', 't6', 't7'];
        const grid = document.getElementById('registerList');
        regs.forEach(r => {
            const div = document.createElement('div');
            div.className = 'reg-item';
            div.innerHTML = `<span class="reg-name">$${r}</span><span class="reg-val">0x00000000</span>`;
            grid.appendChild(div);
        });
    </script>
</body>
</html>
    "#.to_string()
}
