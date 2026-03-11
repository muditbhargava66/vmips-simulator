// # Multi-Core Simulation Foundation
//
// This module provides the foundation for multi-core MIPS processor simulation,
// including core management, synchronization, and inter-core communication.

pub mod core_manager;
pub mod interconnect;
pub mod memory_coherence;
pub mod scheduling;
pub mod simulator_core;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

pub use core_manager::MultiCoreManager;
pub use interconnect::{InterCoreMessage, Interconnect, MessageType};
pub use memory_coherence::{CacheLineState, CoherenceProtocol, CoherenceState};
pub use scheduling::{CoreScheduler, CoreWorkload, SchedulingPolicy};
pub use simulator_core::SimulatorCore;

/// Multi-core configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiCoreConfig {
    /// Number of cores
    pub num_cores: usize,
    /// Scheduling policy
    pub scheduling_policy: SchedulingPolicy,
    /// Memory coherence protocol
    pub coherence_protocol: CoherenceProtocol,
    /// Shared memory size
    pub shared_memory_size: usize,
    /// Inter-core communication settings
    pub interconnect_config: InterconnectConfig,
    /// Core-specific configurations
    pub core_configs: Vec<CoreConfig>,
}

/// Configuration for individual cores
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreConfig {
    /// Core ID
    pub core_id: usize,
    /// Core frequency (MHz)
    pub frequency_mhz: u32,
    /// Private L1 cache size
    pub l1_cache_size: usize,
    /// Enable out-of-order execution
    pub out_of_order: bool,
    /// Pipeline depth
    pub pipeline_depth: usize,
    /// Core type
    pub core_type: CoreType,
}

/// Types of cores in multi-core system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CoreType {
    /// Standard processing core
    Standard,
    /// High-performance core
    Performance,
    /// Energy-efficient core
    Efficiency,
    /// Specialized processing unit
    Specialized(String),
}

/// Interconnect configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterconnectConfig {
    /// Topology type
    pub topology: InterconnectTopology,
    /// Bandwidth per link (MB/s)
    pub link_bandwidth: u32,
    /// Latency per hop (cycles)
    pub hop_latency: u32,
    /// Buffer size for messages
    pub buffer_size: usize,
}

/// Interconnect topology types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InterconnectTopology {
    /// Bus-based interconnect
    Bus,
    /// Ring topology
    Ring,
    /// Mesh topology
    Mesh { width: usize, height: usize },
    /// Crossbar switch
    Crossbar,
    /// Tree topology
    Tree { levels: usize },
}

/// Multi-core execution statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MultiCoreStats {
    /// Total instructions executed across all cores
    pub total_instructions: u64,
    /// Total cycles across all cores
    pub total_cycles: u64,
    /// Instructions per cycle aggregate
    pub aggregate_ipc: f64,
    /// Core utilization percentages
    pub core_utilization: Vec<f64>,
    /// Cache coherence statistics
    pub coherence_stats: CoherenceStats,
    /// Inter-core communication statistics
    pub communication_stats: CommunicationStats,
    /// Load balancing metrics
    pub load_balance_stats: LoadBalanceStats,
}

/// Cache coherence statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CoherenceStats {
    /// Total coherence messages
    pub total_messages: u64,
    /// Cache-to-cache transfers
    pub cache_transfers: u64,
    /// Invalidations sent
    pub invalidations: u64,
    /// Write-back operations
    pub writebacks: u64,
    /// Average coherence latency
    pub avg_coherence_latency: f64,
}

/// Inter-core communication statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommunicationStats {
    /// Total messages sent
    pub messages_sent: u64,
    /// Total messages received
    pub messages_received: u64,
    /// Average message latency
    pub avg_message_latency: f64,
    /// Network utilization
    pub network_utilization: f64,
    /// Congestion events
    pub congestion_events: u64,
}

/// Load balancing statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LoadBalanceStats {
    /// Work distribution variance
    pub load_variance: f64,
    /// Migration events
    pub migrations: u64,
    /// Load balancing overhead
    pub balancing_overhead: f64,
    /// Core idle time percentages
    pub idle_times: Vec<f64>,
}

/// Synchronization primitive types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SyncPrimitive {
    /// Mutex lock
    Mutex,
    /// Semaphore
    Semaphore(u32),
    /// Barrier
    Barrier(usize),
    /// Atomic operation
    Atomic(AtomicOperation),
    /// Condition variable
    CondVar,
}

/// Atomic operation types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AtomicOperation {
    CompareAndSwap,
    FetchAndAdd,
    TestAndSet,
    LoadLinked,
    StoreConditional,
}

/// Multi-core simulation event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MultiCoreEvent {
    /// Core state change
    CoreStateChange {
        core_id: usize,
        old_state: CoreState,
        new_state: CoreState,
    },
    /// Memory access from core
    MemoryAccess {
        core_id: usize,
        address: u32,
        access_type: MemoryAccessType,
        size: usize,
    },
    /// Cache coherence event
    CoherenceEvent {
        event_type: CoherenceEventType,
        cores_involved: Vec<usize>,
        address: u32,
    },
    /// Inter-core message
    InterCoreMessage {
        from_core: usize,
        to_core: usize,
        message_type: MessageType,
        data: Vec<u8>,
    },
    /// Synchronization event
    SynchronizationEvent {
        cores_involved: Vec<usize>,
        primitive: SyncPrimitive,
        action: SyncAction,
    },
}

/// Core execution states
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoreState {
    /// Core is idle
    Idle,
    /// Core is executing instructions
    Running,
    /// Core is waiting for memory
    WaitingMemory,
    /// Core is waiting for synchronization
    WaitingSync,
    /// Core is in debug mode
    Debug,
    /// Core is disabled
    Disabled,
}

/// Memory access types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MemoryAccessType {
    Read,
    Write,
    Instruction,
    Atomic(AtomicOperation),
}

/// Coherence event types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CoherenceEventType {
    InvalidationSent,
    InvalidationReceived,
    CacheLineFetch,
    WriteBack,
    StateTransition,
}

/// Synchronization actions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SyncAction {
    Acquire,
    Release,
    Wait,
    Signal,
    Enter,
    Exit,
}

/// Multi-core simulation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationResult {
    /// Execution statistics
    pub stats: MultiCoreStats,
    /// Events that occurred during simulation
    pub events: Vec<MultiCoreEvent>,
    /// Final core states
    pub final_states: HashMap<usize, CoreState>,
    /// Performance metrics per core
    pub per_core_metrics: HashMap<usize, CorePerformanceMetrics>,
    /// Simulation duration
    pub duration: Duration,
}

/// Performance metrics for individual cores
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorePerformanceMetrics {
    /// Instructions executed
    pub instructions: u64,
    /// Cycles elapsed
    pub cycles: u64,
    /// Instructions per cycle
    pub ipc: f64,
    /// Cache hit rates
    pub cache_hit_rates: HashMap<String, f64>,
    /// Branch prediction accuracy
    pub branch_prediction_accuracy: f64,
    /// Time spent in different states
    pub state_times: HashMap<CoreState, Duration>,
}

impl Default for MultiCoreConfig {
    fn default() -> Self {
        Self {
            num_cores: 2,
            scheduling_policy: SchedulingPolicy::RoundRobin,
            coherence_protocol: CoherenceProtocol::MESI,
            shared_memory_size: 1024 * 1024, // 1MB
            interconnect_config: InterconnectConfig::default(),
            core_configs: vec![
                CoreConfig {
                    core_id: 0,
                    frequency_mhz: 1000,
                    l1_cache_size: 32768,
                    out_of_order: false,
                    pipeline_depth: 5,
                    core_type: CoreType::Standard,
                },
                CoreConfig {
                    core_id: 1,
                    frequency_mhz: 1000,
                    l1_cache_size: 32768,
                    out_of_order: false,
                    pipeline_depth: 5,
                    core_type: CoreType::Standard,
                },
            ],
        }
    }
}

impl Default for InterconnectConfig {
    fn default() -> Self {
        Self {
            topology: InterconnectTopology::Bus,
            link_bandwidth: 1000, // 1 GB/s
            hop_latency: 5,
            buffer_size: 64,
        }
    }
}

impl Default for CoreState {
    fn default() -> Self {
        CoreState::Idle
    }
}

impl CorePerformanceMetrics {
    /// Create new performance metrics
    pub fn new() -> Self {
        Self {
            instructions: 0,
            cycles: 0,
            ipc: 0.0,
            cache_hit_rates: HashMap::new(),
            branch_prediction_accuracy: 0.0,
            state_times: HashMap::new(),
        }
    }

    /// Update IPC calculation
    pub fn update_ipc(&mut self) {
        if self.cycles > 0 {
            self.ipc = self.instructions as f64 / self.cycles as f64;
        }
    }

    /// Add cache hit rate
    pub fn set_cache_hit_rate(&mut self, cache_name: String, hit_rate: f64) {
        self.cache_hit_rates.insert(cache_name, hit_rate);
    }

    /// Add time spent in a state
    pub fn add_state_time(&mut self, state: CoreState, duration: Duration) {
        *self.state_times.entry(state).or_insert(Duration::default()) += duration;
    }
}

impl MultiCoreStats {
    /// Update aggregate IPC
    pub fn update_aggregate_ipc(&mut self) {
        if self.total_cycles > 0 {
            self.aggregate_ipc = self.total_instructions as f64 / self.total_cycles as f64;
        }
    }

    /// Calculate load balance metric (lower is better)
    pub fn calculate_load_balance(&mut self) {
        if self.core_utilization.is_empty() {
            return;
        }

        let mean = self.core_utilization.iter().sum::<f64>() / self.core_utilization.len() as f64;
        let variance = self
            .core_utilization
            .iter()
            .map(|x| (x - mean).powi(2))
            .sum::<f64>()
            / self.core_utilization.len() as f64;

        self.load_balance_stats.load_variance = variance;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multicore_config_creation() {
        let config = MultiCoreConfig::default();
        assert_eq!(config.num_cores, 2);
        assert_eq!(config.core_configs.len(), 2);
        assert_eq!(config.core_configs[0].core_id, 0);
        assert_eq!(config.core_configs[1].core_id, 1);
    }

    #[test]
    fn test_core_performance_metrics() {
        let mut metrics = CorePerformanceMetrics::new();

        metrics.instructions = 1000;
        metrics.cycles = 1200;
        metrics.update_ipc();

        assert!((metrics.ipc - (1000.0 / 1200.0)).abs() < f64::EPSILON);
    }

    #[test]
    fn test_multicore_stats() {
        let mut stats = MultiCoreStats::default();

        stats.total_instructions = 5000;
        stats.total_cycles = 6000;
        stats.update_aggregate_ipc();

        assert!((stats.aggregate_ipc - (5000.0 / 6000.0)).abs() < f64::EPSILON);
    }

    #[test]
    fn test_core_config_serialization() {
        let config = CoreConfig {
            core_id: 0,
            frequency_mhz: 2000,
            l1_cache_size: 65536,
            out_of_order: true,
            pipeline_depth: 7,
            core_type: CoreType::Performance,
        };

        let serialized = serde_json::to_string(&config).unwrap();
        let deserialized: CoreConfig = serde_json::from_str(&serialized).unwrap();

        assert_eq!(config.core_id, deserialized.core_id);
        assert_eq!(config.frequency_mhz, deserialized.frequency_mhz);
        assert_eq!(config.core_type, deserialized.core_type);
    }

    #[test]
    fn test_interconnect_topologies() {
        let bus = InterconnectTopology::Bus;
        let mesh = InterconnectTopology::Mesh {
            width: 2,
            height: 2,
        };
        let tree = InterconnectTopology::Tree { levels: 3 };

        assert_eq!(bus, InterconnectTopology::Bus);
        assert!(matches!(
            mesh,
            InterconnectTopology::Mesh {
                width: 2,
                height: 2
            }
        ));
        assert!(matches!(tree, InterconnectTopology::Tree { levels: 3 }));
    }

    #[test]
    fn test_sync_primitives() {
        let mutex = SyncPrimitive::Mutex;
        let semaphore = SyncPrimitive::Semaphore(5);
        let barrier = SyncPrimitive::Barrier(4);
        let atomic = SyncPrimitive::Atomic(AtomicOperation::CompareAndSwap);

        assert_eq!(mutex, SyncPrimitive::Mutex);
        assert!(matches!(semaphore, SyncPrimitive::Semaphore(5)));
        assert!(matches!(barrier, SyncPrimitive::Barrier(4)));
        assert!(matches!(
            atomic,
            SyncPrimitive::Atomic(AtomicOperation::CompareAndSwap)
        ));
    }

    #[test]
    fn test_load_balance_calculation() {
        let mut stats = MultiCoreStats::default();
        stats.core_utilization = vec![0.8, 0.9, 0.7, 0.85];

        stats.calculate_load_balance();

        // Should have some variance since utilizations are different
        assert!(stats.load_balance_stats.load_variance > 0.0);
    }

    #[test]
    fn test_core_state_transitions() {
        let initial_state = CoreState::Idle;
        let running_state = CoreState::Running;
        let waiting_state = CoreState::WaitingMemory;

        assert_ne!(initial_state, running_state);
        assert_ne!(running_state, waiting_state);
    }

    #[test]
    fn test_multicore_event_creation() {
        let event = MultiCoreEvent::CoreStateChange {
            core_id: 0,
            old_state: CoreState::Idle,
            new_state: CoreState::Running,
        };

        match event {
            MultiCoreEvent::CoreStateChange {
                core_id,
                old_state,
                new_state,
            } => {
                assert_eq!(core_id, 0);
                assert_eq!(old_state, CoreState::Idle);
                assert_eq!(new_state, CoreState::Running);
            },
            _ => panic!("Unexpected event type"),
        }
    }
}
