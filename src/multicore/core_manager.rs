// # Multi-Core Manager
//
// Manages multiple MIPS cores in a multi-core simulation environment.

use crate::multicore::interconnect::Interconnect;
use crate::multicore::memory_coherence::CoherenceController;
use crate::multicore::scheduling::CoreScheduler;
use crate::multicore::simulator_core::SimulatorCore;
use crate::multicore::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// Multi-core simulation manager
pub struct MultiCoreManager {
    /// Configuration
    config: MultiCoreConfig,
    /// Individual simulator cores
    cores: Vec<Arc<Mutex<SimulatorCore>>>,
    /// Shared memory system
    #[allow(dead_code)]
    shared_memory: Arc<Mutex<SharedMemorySystem>>,
    /// Interconnect for inter-core communication
    interconnect: Arc<Mutex<Interconnect>>,
    /// Memory coherence controller
    #[allow(dead_code)]
    coherence_controller: Arc<Mutex<CoherenceController>>,
    /// Core scheduler
    scheduler: Arc<Mutex<CoreScheduler>>,
    /// Simulation statistics
    stats: Arc<Mutex<MultiCoreStats>>,
    /// Event history
    events: Arc<Mutex<Vec<MultiCoreEvent>>>,
    /// Simulation start time
    start_time: Option<Instant>,
    /// Current simulation cycle
    current_cycle: u64,
}

/// Shared memory system for multi-core simulation
pub struct SharedMemorySystem {
    /// Memory contents
    memory: HashMap<u32, u32>,
    /// Memory size in bytes
    size: usize,
    /// Access tracking for coherence
    access_map: HashMap<u32, Vec<usize>>, // address -> list of cores that accessed it
    /// Memory access statistics
    access_stats: MemoryAccessStats,
}

/// Memory access statistics
#[derive(Debug, Clone, Default)]
pub struct MemoryAccessStats {
    pub total_reads: u64,
    pub total_writes: u64,
    pub conflicts: u64,
    pub avg_latency: f64,
}

impl MultiCoreManager {
    /// Create a new multi-core manager
    pub fn new(config: MultiCoreConfig) -> Result<Self, String> {
        let mut cores = Vec::new();

        // Create individual cores
        for core_config in &config.core_configs {
            let core = SimulatorCore::new(core_config.clone());
            cores.push(Arc::new(Mutex::new(core)));
        }

        // Create shared components
        let shared_memory = Arc::new(Mutex::new(SharedMemorySystem::new(
            config.shared_memory_size,
        )));

        // Convert InterconnectTopology to NetworkTopology
        let network_topology = match config.interconnect_config.topology {
            InterconnectTopology::Bus => crate::multicore::interconnect::NetworkTopology::Bus,
            InterconnectTopology::Ring => crate::multicore::interconnect::NetworkTopology::Ring,
            InterconnectTopology::Mesh { width, height } => {
                crate::multicore::interconnect::NetworkTopology::Mesh { width, height }
            },
            InterconnectTopology::Crossbar => {
                crate::multicore::interconnect::NetworkTopology::Crossbar
            },
            InterconnectTopology::Tree { levels } => {
                crate::multicore::interconnect::NetworkTopology::Tree { levels }
            },
        };

        let interconnect = Arc::new(Mutex::new(Interconnect::new(
            network_topology,
            crate::multicore::interconnect::RoutingAlgorithm::Static,
            config.num_cores,
            config.interconnect_config.link_bandwidth,
            config.interconnect_config.hop_latency,
        )));
        let coherence_controller = Arc::new(Mutex::new(CoherenceController::new(
            config.coherence_protocol.clone(),
            config.num_cores,
        )));
        let scheduler = Arc::new(Mutex::new(CoreScheduler::new(
            config.scheduling_policy.clone(),
            config.num_cores,
        )));

        Ok(Self {
            config,
            cores,
            shared_memory,
            interconnect,
            coherence_controller,
            scheduler,
            stats: Arc::new(Mutex::new(MultiCoreStats::default())),
            events: Arc::new(Mutex::new(Vec::new())),
            start_time: None,
            current_cycle: 0,
        })
    }

    /// Start multi-core simulation
    pub fn start_simulation(&mut self) -> Result<(), String> {
        self.start_time = Some(Instant::now());
        self.current_cycle = 0;

        // Initialize all cores
        let mut events_to_record = Vec::new();
        for (core_id, core) in self.cores.iter().enumerate() {
            let mut core = core.lock().unwrap();
            core.set_state(CoreState::Idle);
            events_to_record.push(MultiCoreEvent::CoreStateChange {
                core_id,
                old_state: CoreState::Disabled,
                new_state: CoreState::Idle,
            });
        }

        // Record events after iteration
        for event in events_to_record {
            self.record_event(event);
        }

        log::info!(
            "Multi-core simulation started with {} cores",
            self.config.num_cores
        );
        Ok(())
    }

    /// Execute one simulation cycle across all cores
    pub fn execute_cycle(&mut self) -> Result<bool, String> {
        self.current_cycle += 1;
        let mut any_core_active = false;

        // Get work assignments from scheduler
        let _workloads = {
            let mut scheduler = self.scheduler.lock().unwrap();
            scheduler.schedule()
        };

        // Execute cycle for each core
        for core_id in 0..self.cores.len() {
            if let Some(core_arc) = self.cores.get(core_id) {
                let mut core = core_arc.lock().unwrap();

                if *core.get_state() == CoreState::Running || *core.get_state() == CoreState::Idle {
                    any_core_active = true;

                    // Execute core cycle
                    match core.execute_cycle() {
                        Ok(should_continue) => {
                            if !should_continue {
                                core.set_state(CoreState::Idle);
                            }
                        },
                        Err(e) => {
                            log::error!("Core {} execution error: {}", core_id, e);
                            let old_state = core.get_state().clone();
                            core.set_state(CoreState::Debug);
                            // Store event to record after the loop
                            drop(core); // Release the lock early
                            self.record_event(MultiCoreEvent::CoreStateChange {
                                core_id,
                                old_state,
                                new_state: CoreState::Debug,
                            });
                        },
                    }
                }
            }
        }

        // Process inter-core communication
        self.process_interconnect_messages()?;

        // Handle memory coherence
        self.handle_coherence_events()?;

        // Update statistics
        self.update_statistics()?;

        // Check for simulation completion
        Ok(any_core_active)
    }

    /// Stop multi-core simulation
    pub fn stop_simulation(&mut self) -> Result<SimulationResult, String> {
        let duration = self
            .start_time
            .map(|start| start.elapsed())
            .unwrap_or_default();

        // Stop all cores
        let mut events_to_record = Vec::new();
        for (core_id, core) in self.cores.iter().enumerate() {
            let mut core = core.lock().unwrap();
            let old_state = core.get_state().clone();
            core.set_state(CoreState::Idle);
            events_to_record.push(MultiCoreEvent::CoreStateChange {
                core_id,
                old_state,
                new_state: CoreState::Idle,
            });
        }

        // Record events after iteration
        for event in events_to_record {
            self.record_event(event);
        }

        // Collect final statistics and states
        let stats = self.stats.lock().unwrap().clone();
        let events = self.events.lock().unwrap().clone();
        let mut final_states = HashMap::new();
        let mut per_core_metrics = HashMap::new();

        for (core_id, core) in self.cores.iter().enumerate() {
            let core = core.lock().unwrap();
            final_states.insert(core_id, core.get_state().clone());
            per_core_metrics.insert(core_id, core.get_metrics().clone());
        }

        log::info!(
            "Multi-core simulation stopped after {} cycles in {:?}",
            self.current_cycle,
            duration
        );

        Ok(SimulationResult {
            stats,
            events,
            final_states,
            per_core_metrics,
            duration,
        })
    }

    /// Load program into specific core
    pub fn load_program(&mut self, core_id: usize, program: &[u32]) -> Result<(), String> {
        if core_id >= self.cores.len() {
            return Err(format!("Invalid core ID: {}", core_id));
        }

        let mut core = self.cores[core_id].lock().unwrap();
        // Load program into core memory (simplified implementation)
        for (i, &instruction) in program.iter().enumerate() {
            let address = (i * 4) as u32;
            core.write_memory(address, instruction)?;
        }
        core.set_state(CoreState::Running);

        log::info!(
            "Program loaded into core {}: {} instructions",
            core_id,
            program.len()
        );
        Ok(())
    }

    /// Get current state of all cores
    pub fn get_cores_state(&self) -> HashMap<usize, CoreState> {
        let mut states = HashMap::new();
        for (core_id, core) in self.cores.iter().enumerate() {
            let core = core.lock().unwrap();
            states.insert(core_id, core.get_state().clone());
        }
        states
    }

    /// Get current simulation statistics
    pub fn get_statistics(&self) -> MultiCoreStats {
        self.stats.lock().unwrap().clone()
    }

    /// Send message between cores
    pub fn send_inter_core_message(
        &mut self,
        from_core: usize,
        to_core: usize,
        message_type: crate::multicore::interconnect::MessageType,
        data: Vec<u8>,
    ) -> Result<(), String> {
        let _message_id = {
            let mut interconnect = self.interconnect.lock().unwrap();
            interconnect.send_message(
                from_core,
                to_core,
                message_type.clone(),
                data.clone(),
                0, // priority
            )
        };

        self.record_event(MultiCoreEvent::InterCoreMessage {
            from_core,
            to_core,
            message_type,
            data,
        });

        Ok(())
    }

    /// Process messages through interconnect
    fn process_interconnect_messages(&mut self) -> Result<(), String> {
        let mut interconnect = self.interconnect.lock().unwrap();
        interconnect.process_cycle();
        Ok(())
    }

    /// Handle memory coherence events
    fn handle_coherence_events(&mut self) -> Result<(), String> {
        // Simplified coherence handling
        Ok(())
    }

    /// Handle synchronization primitives
    #[allow(dead_code)]
    fn handle_synchronization(
        &mut self,
        requesting_core: usize,
        primitive: SyncPrimitive,
        _action: SyncAction,
    ) -> Result<Vec<usize>, String> {
        // Simplified synchronization handling
        // In a full implementation, this would manage locks, barriers, etc.
        match primitive {
            SyncPrimitive::Barrier(count) => {
                // For barrier, all cores must reach the barrier
                Ok((0..count).collect())
            },
            _ => {
                // For other primitives, typically just the requesting core
                Ok(vec![requesting_core])
            },
        }
    }

    /// Update simulation statistics
    fn update_statistics(&mut self) -> Result<(), String> {
        let mut stats = self.stats.lock().unwrap();

        // Collect per-core statistics
        let mut total_instructions = 0;
        let mut total_cycles = 0;
        let mut utilizations = Vec::new();

        for (_core_id, core_arc) in self.cores.iter().enumerate() {
            let core = core_arc.lock().unwrap();
            let metrics = core.get_metrics();

            total_instructions += metrics.instructions;
            total_cycles += metrics.cycles;

            // Calculate utilization (simplified)
            let utilization = if self.current_cycle > 0 {
                metrics.cycles as f64 / self.current_cycle as f64
            } else {
                0.0
            };
            utilizations.push(utilization);
        }

        stats.total_instructions = total_instructions;
        stats.total_cycles = total_cycles;
        stats.core_utilization = utilizations;
        stats.update_aggregate_ipc();
        stats.calculate_load_balance();

        Ok(())
    }

    /// Record simulation event
    fn record_event(&mut self, event: MultiCoreEvent) {
        let mut events = self.events.lock().unwrap();
        events.push(event);

        // Limit event history size
        if events.len() > 10000 {
            events.remove(0);
        }
    }

    /// Get number of cores
    pub fn get_num_cores(&self) -> usize {
        self.config.num_cores
    }

    /// Get core configuration
    pub fn get_core_config(&self, core_id: usize) -> Option<&CoreConfig> {
        self.config.core_configs.get(core_id)
    }
}

impl SharedMemorySystem {
    /// Create new shared memory system
    pub fn new(size: usize) -> Self {
        Self {
            memory: HashMap::new(),
            size,
            access_map: HashMap::new(),
            access_stats: MemoryAccessStats::default(),
        }
    }

    /// Read from shared memory
    pub fn read(&mut self, address: u32, core_id: usize) -> Result<u32, String> {
        if address as usize >= self.size {
            return Err(format!("Address {} out of bounds", address));
        }

        // Track access
        self.access_map
            .entry(address)
            .or_insert_with(Vec::new)
            .push(core_id);
        self.access_stats.total_reads += 1;

        Ok(self.memory.get(&address).copied().unwrap_or(0))
    }

    /// Write to shared memory
    pub fn write(&mut self, address: u32, value: u32, core_id: usize) -> Result<(), String> {
        if address as usize >= self.size {
            return Err(format!("Address {} out of bounds", address));
        }

        // Track access
        self.access_map
            .entry(address)
            .or_insert_with(Vec::new)
            .push(core_id);
        self.access_stats.total_writes += 1;

        // Check for conflicts (multiple cores accessing same address)
        if let Some(accessors) = self.access_map.get(&address) {
            if accessors.len() > 1 {
                self.access_stats.conflicts += 1;
            }
        }

        self.memory.insert(address, value);
        Ok(())
    }

    /// Get memory access statistics
    pub fn get_stats(&self) -> &MemoryAccessStats {
        &self.access_stats
    }

    /// Clear access tracking for coherence
    pub fn clear_access_tracking(&mut self) {
        self.access_map.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multicore_manager_creation() {
        let config = MultiCoreConfig::default();
        let manager = MultiCoreManager::new(config);
        assert!(manager.is_ok());

        let manager = manager.unwrap();
        assert_eq!(manager.get_num_cores(), 2);
    }

    #[test]
    fn test_shared_memory_system() {
        let mut memory = SharedMemorySystem::new(1024);

        // Test write and read
        assert!(memory.write(0x100, 0xDEADBEEF, 0).is_ok());
        assert_eq!(memory.read(0x100, 0).unwrap(), 0xDEADBEEF);

        // Test bounds checking
        assert!(memory.write(2048, 0, 0).is_err());
        assert!(memory.read(2048, 0).is_err());
    }

    #[test]
    fn test_memory_access_tracking() {
        let mut memory = SharedMemorySystem::new(1024);

        // Multiple cores accessing same address
        memory.write(0x100, 0x1234, 0).unwrap();
        memory.read(0x100, 1).unwrap();
        memory.write(0x100, 0x5678, 2).unwrap();

        let stats = memory.get_stats();
        assert_eq!(stats.total_reads, 1);
        assert_eq!(stats.total_writes, 2);
        assert!(stats.conflicts > 0);
    }

    #[test]
    fn test_multicore_event_handling() {
        let event = MultiCoreEvent::MemoryAccess {
            core_id: 0,
            address: 0x1000,
            access_type: MemoryAccessType::Read,
            size: 4,
        };

        match event {
            MultiCoreEvent::MemoryAccess {
                core_id,
                address,
                access_type,
                size,
            } => {
                assert_eq!(core_id, 0);
                assert_eq!(address, 0x1000);
                assert_eq!(access_type, MemoryAccessType::Read);
                assert_eq!(size, 4);
            },
            _ => panic!("Unexpected event type"),
        }
    }
}
