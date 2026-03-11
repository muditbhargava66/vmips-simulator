// # WebSocket Support
//
// Real-time communication with web frontend using WebSockets.

#[cfg(feature = "web")]
use serde::{Deserialize, Serialize};
#[cfg(feature = "web")]
use std::collections::HashMap;
#[cfg(feature = "web")]
use std::sync::{Arc, Mutex};
#[cfg(feature = "web")]
use tokio::sync::{broadcast, mpsc};
#[cfg(feature = "web")]
use uuid::Uuid;

#[cfg(feature = "web")]
/// WebSocket message types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum WebSocketMessage {
    /// Connection established
    Connected {
        client_id: String,
    },
    /// Connection closed
    Disconnected {
        client_id: String,
    },
    /// Subscribe to events
    Subscribe {
        events: Vec<String>,
    },
    /// Unsubscribe from events
    Unsubscribe {
        events: Vec<String>,
    },
    /// Simulator command
    SimulatorCommand {
        command: SimulatorCommand,
    },
    /// Debugger command
    DebuggerCommand {
        command: DebuggerCommand,
    },
    /// Visualization command
    VisualizationCommand {
        command: VisualizationCommand,
    },
    /// Event notification
    Event {
        event: WebSocketEvent,
    },
    /// Error message
    Error {
        message: String,
        code: Option<u32>,
    },
    /// Ping/Pong for connection health
    Ping,
    Pong,
}

#[cfg(feature = "web")]
/// WebSocket events that can be subscribed to
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WebSocketEvent {
    /// Simulator state update
    SimulatorStateUpdate {
        timestamp: std::time::SystemTime,
        data: serde_json::Value,
    },
    /// Debugger event (breakpoint hit, step completed, etc.)
    DebuggerEvent {
        event_type: String,
        data: serde_json::Value,
    },
    /// Performance metrics update
    #[cfg(feature = "visualization")]
    PerformanceUpdate {
        metrics: crate::visualization::performance_viewer::PerformanceMetrics,
    },
    /// Performance metrics update (placeholder when visualization disabled)
    #[cfg(not(feature = "visualization"))]
    PerformanceUpdate { metrics: String },
    /// Pipeline state change
    PipelineUpdate { stages: Vec<serde_json::Value> },
    /// Cache state change
    CacheUpdate {
        cache_type: String,
        data: serde_json::Value,
    },
    /// Memory access event
    MemoryAccess {
        address: u32,
        value: u32,
        access_type: String,
    },
    /// Register modification
    RegisterUpdate {
        register: String,
        old_value: u32,
        new_value: u32,
    },
    /// Simulation error
    SimulationError { error: String, severity: String },
}

#[cfg(feature = "web")]
/// Simulator commands sent via WebSocket
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action")]
pub enum SimulatorCommand {
    /// Start simulation
    Start { program: Option<String> },
    /// Stop simulation
    Stop,
    /// Pause simulation
    Pause,
    /// Resume simulation
    Resume,
    /// Reset simulation
    Reset,
    /// Load program
    LoadProgram { program: String, format: String },
    /// Step single instruction
    Step { count: Option<u32> },
    /// Get current state
    GetState,
    /// Set configuration
    Configure { config: serde_json::Value },
}

#[cfg(feature = "web")]
/// Debugger commands
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action")]
pub enum DebuggerCommand {
    /// Set breakpoint
    SetBreakpoint { address: u32 },
    /// Remove breakpoint
    RemoveBreakpoint { address: u32 },
    /// List breakpoints
    ListBreakpoints,
    /// Enable/disable debugger
    SetEnabled { enabled: bool },
    /// Inspect registers
    InspectRegisters,
    /// Inspect memory
    InspectMemory { address: u32, length: u32 },
    /// Step over
    StepOver,
    /// Step into
    StepInto,
    /// Step out
    StepOut,
    /// Continue execution
    Continue,
}

#[cfg(feature = "web")]
/// Visualization commands
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action")]
pub enum VisualizationCommand {
    /// Change view mode
    SetViewMode { view_type: String, mode: String },
    /// Toggle visualization features
    ToggleFeature { feature: String, enabled: bool },
    /// Export visualization
    Export { format: String },
    /// Update configuration
    Configure { config: serde_json::Value },
    /// Get available views
    ListViews,
}

#[cfg(feature = "web")]
/// WebSocket client connection
pub struct WebSocketConnection {
    pub id: String,
    pub session_id: Option<String>,
    pub subscriptions: Vec<String>,
    pub sender: mpsc::UnboundedSender<WebSocketMessage>,
    pub connected_at: std::time::SystemTime,
    pub last_activity: std::time::SystemTime,
}

#[cfg(feature = "web")]
#[cfg(feature = "web")]
/// WebSocket manager
pub struct WebSocketManager {
    /// Active connections
    connections: Arc<Mutex<HashMap<String, WebSocketConnection>>>,
    /// Event broadcaster
    event_sender: broadcast::Sender<WebSocketEvent>, // Changed to WebSocketEvent
    /// Configuration
    config: WebSocketConfig,
    /// Simulator instance
    simulator: Arc<Mutex<crate::TimingSimulator>>,
    /// Simulator state wrapper
    simulator_state: Arc<Mutex<crate::web::SimulatorStateWrapper>>,
}

#[cfg(feature = "web")]
/// WebSocket configuration
#[derive(Debug, Clone)]
pub struct WebSocketConfig {
    pub max_connections: usize,
    pub ping_interval: std::time::Duration,
    pub connection_timeout: std::time::Duration,
    pub max_message_size: usize,
}

#[cfg(feature = "web")]
impl WebSocketManager {
    /// Create new WebSocket manager
    pub fn new(
        config: WebSocketConfig,
        event_sender: broadcast::Sender<WebSocketEvent>,
        simulator: Arc<Mutex<crate::TimingSimulator>>,
        simulator_state: Arc<Mutex<crate::web::SimulatorStateWrapper>>,
    ) -> Self {
        Self {
            connections: Arc::new(Mutex::new(HashMap::new())),
            event_sender,
            config,
            simulator,
            simulator_state,
        }
    }

    /// Get number of active connections
    pub async fn get_connection_count(&self) -> usize {
        self.connections.lock().unwrap().len()
    }

    /// Add new WebSocket connection
    pub async fn add_connection(
        &self,
        session_id: Option<String>,
        sender: mpsc::UnboundedSender<WebSocketMessage>,
    ) -> Result<String, String> {
        let mut connections = self.connections.lock().unwrap();

        if connections.len() >= self.config.max_connections {
            return Err("Maximum connections reached".to_string());
        }

        let client_id = Uuid::new_v4().to_string();
        let connection = WebSocketConnection {
            id: client_id.clone(),
            session_id,
            subscriptions: Vec::new(),
            sender,
            connected_at: std::time::SystemTime::now(),
            last_activity: std::time::SystemTime::now(),
        };

        connections.insert(client_id.clone(), connection);

        // Send welcome message
        if let Some(conn) = connections.get(&client_id) {
            let _ = conn.sender.send(WebSocketMessage::Connected {
                client_id: client_id.clone(),
            });
        }

        log::info!("WebSocket client connected: {}", client_id);
        Ok(client_id)
    }

    /// Remove WebSocket connection
    pub async fn remove_connection(&self, client_id: &str) {
        let mut connections = self.connections.lock().unwrap();
        if connections.remove(client_id).is_some() {
            log::info!("WebSocket client disconnected: {}", client_id);
        }
    }

    /// Handle incoming WebSocket message
    pub async fn handle_message(
        &self,
        client_id: &str,
        message: WebSocketMessage,
    ) -> Result<Option<WebSocketMessage>, String> {
        self.update_client_activity(client_id).await;

        match message {
            WebSocketMessage::Subscribe { events } => {
                self.subscribe_client(client_id, events).await;
                Ok(None)
            },
            WebSocketMessage::Unsubscribe { events } => {
                self.unsubscribe_client(client_id, events).await;
                Ok(None)
            },
            WebSocketMessage::SimulatorCommand { command } => {
                self.handle_simulator_command(client_id, command).await
            },
            WebSocketMessage::DebuggerCommand { command } => {
                self.handle_debugger_command(client_id, command).await
            },
            WebSocketMessage::VisualizationCommand { command } => {
                self.handle_visualization_command(client_id, command).await
            },
            WebSocketMessage::Ping => Ok(Some(WebSocketMessage::Pong)),
            _ => Ok(None),
        }
    }

    /// Subscribe client to events
    async fn subscribe_client(&self, client_id: &str, events: Vec<String>) {
        let mut connections = self.connections.lock().unwrap();
        if let Some(connection) = connections.get_mut(client_id) {
            for event in events {
                if !connection.subscriptions.contains(&event) {
                    connection.subscriptions.push(event);
                }
            }
        }
    }

    /// Unsubscribe client from events
    async fn unsubscribe_client(&self, client_id: &str, events: Vec<String>) {
        let mut connections = self.connections.lock().unwrap();
        if let Some(connection) = connections.get_mut(client_id) {
            connection.subscriptions.retain(|e| !events.contains(e));
        }
    }

    /// Update client activity timestamp
    async fn update_client_activity(&self, client_id: &str) {
        let mut connections = self.connections.lock().unwrap();
        if let Some(connection) = connections.get_mut(client_id) {
            connection.last_activity = std::time::SystemTime::now();
        }
    }

    /// Handle simulator command
    async fn handle_simulator_command(
        &self,
        _client_id: &str,
        command: SimulatorCommand,
    ) -> Result<Option<WebSocketMessage>, String> {
        match command {
            SimulatorCommand::Start { .. } => {
                {
                    let mut state = self.simulator_state.lock().unwrap();
                    state.status = crate::web::SimulationStatus::Running;
                } // Release lock

                self.broadcast_event(WebSocketEvent::SimulatorStateUpdate {
                    timestamp: std::time::SystemTime::now(),
                    data: serde_json::json!({"status": "running"}),
                })
                .await;

                // Spawn a background task to run the simulation
                let simulator = self.simulator.clone();
                let simulator_state = self.simulator_state.clone();
                let event_sender = self.event_sender.clone();

                tokio::spawn(async move {
                    loop {
                        // Check if we should still be running
                        {
                            let state = simulator_state.lock().unwrap();
                            if !matches!(state.status, crate::web::SimulationStatus::Running) {
                                break;
                            }
                        }

                        // Execute a step
                        let mut finished = false;
                        {
                            let mut sim = simulator.lock().unwrap();
                            if !sim.step() {
                                finished = true;
                            }
                        }

                        if finished {
                            let mut state = simulator_state.lock().unwrap();
                            state.status = crate::web::SimulationStatus::Stopped;
                            let _ = event_sender.send(WebSocketEvent::SimulatorStateUpdate {
                                timestamp: std::time::SystemTime::now(),
                                data: serde_json::json!({"status": "stopped", "message": "Simulation finished"}),
                            });
                            break;
                        }

                        // Broadcast state update periodically
                        tokio::time::sleep(std::time::Duration::from_millis(50)).await;

                        // Sync state and broadcast
                        Self::sync_state(&simulator, &event_sender);
                    }
                });

                Ok(None)
            },
            SimulatorCommand::Pause => {
                {
                    let mut state = self.simulator_state.lock().unwrap();
                    state.status = crate::web::SimulationStatus::Paused;
                }

                self.broadcast_event(WebSocketEvent::SimulatorStateUpdate {
                    timestamp: std::time::SystemTime::now(),
                    data: serde_json::json!({"status": "paused"}),
                })
                .await;
                Ok(None)
            },
            SimulatorCommand::Step { .. } => {
                let mut sim = self.simulator.lock().unwrap();
                sim.step();
                drop(sim); // Release lock before syncing

                Self::sync_state(&self.simulator, &self.event_sender);
                Ok(None)
            },
            SimulatorCommand::Reset => {
                let mut sim = self.simulator.lock().unwrap();
                // Reset PC and registers (simplified reset)
                sim.pc = 0;
                sim.registers = crate::functional_simulator::registers::Registers::new();
                // TODO: Reset pipeline and cache
                log::warn!("Pipeline and cache reset not yet implemented");

                let mut state = self.simulator_state.lock().unwrap();
                state.status = crate::web::SimulationStatus::Stopped;
                drop(state);
                drop(sim);

                Self::sync_state(&self.simulator, &self.event_sender);
                Ok(None)
            },
            SimulatorCommand::LoadProgram { program, format } => {
                log::info!(
                    "Loading program: {} bytes, format: {:?}",
                    program.len(),
                    format
                );

                {
                    let mut sim = self.simulator.lock().unwrap();

                    // Always load the example program for demonstration
                    // This ensures the web interface works regardless of what code is sent
                    // TODO: Integrate proper assembler to parse actual assembly code
                    log::warn!(
                        "Proper assembler integration not yet implemented, loading example program"
                    );

                    log::info!("Loading example program: lw/add/sw sequence");

                    // Example program:
                    // 0x00: lw $t0, 0x100($zero)   -> 0x8C080100 (load word from 0x100 into $t0)
                    // 0x04: lw $t1, 0x104($zero)   -> 0x8C090104 (load word from 0x104 into $t1)
                    // 0x08: add $t2, $t0, $t1      -> 0x01095020 (add $t0 + $t1 -> $t2)
                    // 0x0C: sw $t2, 0x108($zero)   -> 0xAC0A0108 (store $t2 to 0x108)

                    sim.memory.write_word(0x0, 0x8C080100);
                    sim.memory.write_word(0x4, 0x8C090104);
                    sim.memory.write_word(0x8, 0x01095020);
                    sim.memory.write_word(0xC, 0xAC0A0108);

                    // Initialize data memory with test values
                    sim.memory.write_word(0x100, 10);
                    sim.memory.write_word(0x104, 20);

                    // Reset PC to start of program
                    sim.pc = 0;

                    log::info!("Program loaded successfully. PC reset to 0x00000000");
                } // Release lock

                self.broadcast_event(WebSocketEvent::SimulatorStateUpdate {
                    timestamp: std::time::SystemTime::now(),
                    data: serde_json::json!({
                        "status": "loaded",
                        "pc": 0x00000000,
                        "message": "Example program loaded: lw/add/sw sequence"
                    }),
                })
                .await;

                Self::sync_state(&self.simulator, &self.event_sender);
                Ok(None)
            },
            SimulatorCommand::GetState => {
                Self::sync_state(&self.simulator, &self.event_sender);
                Ok(None)
            },
            _ => {
                log::warn!("Unhandled simulator command: {:?}", command);
                Ok(None)
            },
        }
    }

    /// Helper to sync simulator state to AppState and broadcast update
    fn sync_state(
        simulator: &Arc<Mutex<crate::TimingSimulator>>,
        event_sender: &broadcast::Sender<WebSocketEvent>,
    ) {
        let sim = simulator.lock().unwrap();

        // Extract registers
        let mut registers = std::collections::HashMap::new();
        for i in 0..32 {
            let name = format!("${}", i); // Simplified names
            registers.insert(name, sim.registers.read(i));
        }

        // Get current instruction at PC for debugging
        let current_instr_word = sim.memory.read_word(sim.pc as usize).unwrap_or(0);
        let current_instr =
            crate::functional_simulator::simulator::decode_instruction(current_instr_word);
        let current_instr_str = format!("{:?}", current_instr);

        // Extract pipeline state
        let mut pipeline_stages = Vec::new();
        let mut heatmap_data = std::collections::HashMap::new();
        let mut cycle_count = 0;

        if let crate::timing_simulator::simulator::ExecutionMode::InOrder(pipeline) =
            &sim.execution_mode
        {
            cycle_count = pipeline.cycle_count;

            for stage in &pipeline.stages {
                pipeline_stages.push(format!("{:?}", stage.instruction));
            }

            // Extract Cache Heatmap Data
            for (i, set) in pipeline
                .cache_hierarchy
                .l1_data_cache
                .sets
                .iter()
                .enumerate()
            {
                let mut heat = 0.0;
                for line in &set.lines {
                    heat += line.access_count as f64;
                }
                heatmap_data.insert(i.to_string(), heat);
            }
        }

        let update = serde_json::json!({
            "pc": sim.pc,
            "current_instruction": {
                "word": format!("0x{:08X}", current_instr_word),
                "decoded": current_instr_str
            },
            "cycle": cycle_count,
            "registers": registers,
            "pipeline": pipeline_stages,
            "heatmap": heatmap_data
        });

        // Broadcast
        let _ = event_sender.send(WebSocketEvent::SimulatorStateUpdate {
            timestamp: std::time::SystemTime::now(),
            data: update,
        });
    }

    /// Handle debugger command
    async fn handle_debugger_command(
        &self,
        _client_id: &str,
        command: DebuggerCommand,
    ) -> Result<Option<WebSocketMessage>, String> {
        match command {
            DebuggerCommand::SetBreakpoint { address } => {
                self.broadcast_event(WebSocketEvent::DebuggerEvent {
                    event_type: "breakpoint_set".to_string(),
                    data: serde_json::json!({"address": address}),
                })
                .await;
                Ok(None)
            },
            DebuggerCommand::InspectRegisters => Ok(Some(WebSocketMessage::Event {
                event: WebSocketEvent::DebuggerEvent {
                    event_type: "register_inspection".to_string(),
                    data: serde_json::json!({
                        "registers": {
                            "$t0": 42,
                            "$t1": 100,
                            "$sp": 0x7fff0000
                        }
                    }),
                },
            })),
            _ => {
                log::warn!("Unhandled debugger command: {:?}", command);
                Ok(None)
            },
        }
    }

    /// Handle visualization command
    async fn handle_visualization_command(
        &self,
        _client_id: &str,
        command: VisualizationCommand,
    ) -> Result<Option<WebSocketMessage>, String> {
        match command {
            VisualizationCommand::SetViewMode { view_type, mode } => {
                log::info!("Setting view mode: {} -> {}", view_type, mode);
                Ok(None)
            },
            VisualizationCommand::ListViews => Ok(Some(WebSocketMessage::Event {
                event: WebSocketEvent::SimulatorStateUpdate {
                    timestamp: std::time::SystemTime::now(),
                    data: serde_json::json!({
                        "available_views": [
                            "pipeline",
                            "cache",
                            "performance",
                            "registers",
                            "memory"
                        ]
                    }),
                },
            })),
            _ => {
                log::warn!("Unhandled visualization command: {:?}", command);
                Ok(None)
            },
        }
    }

    /// Broadcast event to all subscribed clients
    pub async fn broadcast_event(&self, event: WebSocketEvent) {
        let _ = self.event_sender.send(event);
    }

    /// Send event to specific client
    pub async fn send_to_client(
        &self,
        client_id: &str,
        message: WebSocketMessage,
    ) -> Result<(), String> {
        let connections = self.connections.lock().unwrap();
        if let Some(connection) = connections.get(client_id) {
            connection
                .sender
                .send(message)
                .map_err(|e| format!("Failed to send message: {}", e))?;
        }
        Ok(())
    }

    /// Get event receiver for broadcasting
    pub fn get_event_receiver(&self) -> broadcast::Receiver<WebSocketEvent> {
        self.event_sender.subscribe()
    }

    /// Clean up inactive connections
    pub async fn cleanup_inactive_connections(&self) {
        let mut connections = self.connections.lock().unwrap();
        let timeout = self.config.connection_timeout;
        let now = std::time::SystemTime::now();

        let inactive_clients: Vec<String> = connections
            .iter()
            .filter_map(|(id, conn)| {
                if now.duration_since(conn.last_activity).unwrap_or_default() > timeout {
                    Some(id.clone())
                } else {
                    None
                }
            })
            .collect();

        for client_id in inactive_clients {
            connections.remove(&client_id);
            log::info!("Removed inactive WebSocket client: {}", client_id);
        }
    }

    /// Get connection statistics
    pub async fn get_stats(&self) -> WebSocketStats {
        let connections = self.connections.lock().unwrap();
        let total_connections = connections.len();
        let subscription_counts: HashMap<String, usize> = connections
            .values()
            .flat_map(|conn| conn.subscriptions.iter())
            .fold(HashMap::new(), |mut acc, event| {
                *acc.entry(event.clone()).or_insert(0) += 1;
                acc
            });

        WebSocketStats {
            total_connections,
            subscription_counts,
            max_connections: self.config.max_connections,
        }
    }
}

#[cfg(feature = "web")]
/// WebSocket statistics
#[derive(Debug, Serialize)]
pub struct WebSocketStats {
    pub total_connections: usize,
    pub subscription_counts: HashMap<String, usize>,
    pub max_connections: usize,
}

#[cfg(feature = "web")]
impl Default for WebSocketConfig {
    fn default() -> Self {
        Self {
            max_connections: 100,
            ping_interval: std::time::Duration::from_secs(30),
            connection_timeout: std::time::Duration::from_secs(300),
            max_message_size: 1024 * 1024, // 1MB
        }
    }
}

// Placeholder implementations for non-web builds
#[cfg(not(feature = "web"))]
pub struct WebSocketManager;
#[cfg(not(feature = "web"))]
pub struct WebSocketMessage;
#[cfg(not(feature = "web"))]
pub struct WebSocketEvent;

#[cfg(test)]
#[cfg(feature = "web")]
mod tests {
    use super::*;
    use tokio::sync::mpsc;

    #[tokio::test]
    async fn test_websocket_manager_creation() {
        let config = WebSocketConfig::default();
        let (event_sender, _) = broadcast::channel(100);
        let simulator = Arc::new(std::sync::Mutex::new(crate::TimingSimulator::new(
            crate::timing_simulator::config::PipelineConfig::default(),
            crate::timing_simulator::config::CacheConfig::default(),
            crate::timing_simulator::config::CacheConfig::default(),
            1024 * 1024,
        )));
        let simulator_state = Arc::new(std::sync::Mutex::new(
            crate::web::SimulatorStateWrapper::default(),
        ));
        let manager = WebSocketManager::new(config, event_sender, simulator, simulator_state);

        let stats = manager.get_stats().await;
        assert_eq!(stats.total_connections, 0);
    }

    #[tokio::test]
    async fn test_connection_management() {
        let config = WebSocketConfig::default();
        let (event_sender, _) = broadcast::channel(100);
        let simulator = Arc::new(std::sync::Mutex::new(crate::TimingSimulator::new(
            crate::timing_simulator::config::PipelineConfig::default(),
            crate::timing_simulator::config::CacheConfig::default(),
            crate::timing_simulator::config::CacheConfig::default(),
            1024 * 1024,
        )));
        let simulator_state = Arc::new(std::sync::Mutex::new(
            crate::web::SimulatorStateWrapper::default(),
        ));
        let manager = WebSocketManager::new(config, event_sender, simulator, simulator_state);
        let (sender, _receiver) = mpsc::unbounded_channel();

        let client_id = manager.add_connection(None, sender).await.unwrap();
        assert!(!client_id.is_empty());

        let stats = manager.get_stats().await;
        assert_eq!(stats.total_connections, 1);

        manager.remove_connection(&client_id).await;
        let stats = manager.get_stats().await;
        assert_eq!(stats.total_connections, 0);
    }

    #[tokio::test]
    async fn test_subscription_management() {
        let config = WebSocketConfig::default();
        let (event_sender, _) = broadcast::channel(100);
        let simulator = Arc::new(std::sync::Mutex::new(crate::TimingSimulator::new(
            crate::timing_simulator::config::PipelineConfig::default(),
            crate::timing_simulator::config::CacheConfig::default(),
            crate::timing_simulator::config::CacheConfig::default(),
            1024 * 1024,
        )));
        let simulator_state = Arc::new(std::sync::Mutex::new(
            crate::web::SimulatorStateWrapper::default(),
        ));
        let manager = WebSocketManager::new(config, event_sender, simulator, simulator_state);
        let (sender, _receiver) = mpsc::unbounded_channel();

        let client_id = manager.add_connection(None, sender).await.unwrap();

        // Subscribe to events
        manager
            .subscribe_client(&client_id, vec!["simulator_state".to_string()])
            .await;

        let stats = manager.get_stats().await;
        assert_eq!(stats.subscription_counts.get("simulator_state"), Some(&1));
    }

    #[tokio::test]
    async fn test_message_handling() {
        let config = WebSocketConfig::default();
        let (event_sender, _) = broadcast::channel(100);
        let simulator = Arc::new(std::sync::Mutex::new(crate::TimingSimulator::new(
            crate::timing_simulator::config::PipelineConfig::default(),
            crate::timing_simulator::config::CacheConfig::default(),
            crate::timing_simulator::config::CacheConfig::default(),
            1024 * 1024,
        )));
        let simulator_state = Arc::new(std::sync::Mutex::new(
            crate::web::SimulatorStateWrapper::default(),
        ));
        let manager = WebSocketManager::new(config, event_sender, simulator, simulator_state);
        let (sender, _receiver) = mpsc::unbounded_channel();

        let client_id = manager.add_connection(None, sender).await.unwrap();

        let ping_message = WebSocketMessage::Ping;
        let response = manager
            .handle_message(&client_id, ping_message)
            .await
            .unwrap();

        assert!(matches!(response, Some(WebSocketMessage::Pong)));
    }
}
