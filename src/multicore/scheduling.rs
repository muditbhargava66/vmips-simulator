// # Multi-Core Scheduling Infrastructure
//
// This module implements scheduling algorithms and workload management
// for multi-core simulation environments.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

/// Scheduling policies for multi-core systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SchedulingPolicy {
    /// Round-robin scheduling
    RoundRobin,
    /// Priority-based scheduling
    Priority,
    /// Shortest job first
    ShortestJobFirst,
    /// Load balancing scheduler
    LoadBalanced,
    /// Work stealing scheduler
    WorkStealing,
    /// Gang scheduling (co-scheduling)
    Gang,
}

/// Core workload description
#[derive(Debug, Clone)]
pub struct CoreWorkload {
    /// Workload ID
    pub id: u64,
    /// Core assignment
    pub assigned_core: Option<usize>,
    /// Workload priority
    pub priority: u8,
    /// Estimated execution time
    pub estimated_duration: Duration,
    /// Workload type
    pub workload_type: WorkloadType,
    /// Dependencies on other workloads
    pub dependencies: Vec<u64>,
    /// Resource requirements
    pub resource_requirements: ResourceRequirements,
    /// Current state
    pub state: WorkloadState,
    /// Actual start time
    pub start_time: Option<Instant>,
    /// Completion time
    pub completion_time: Option<Instant>,
}

/// Types of workloads
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum WorkloadType {
    /// CPU-intensive computation
    Compute,
    /// Memory-intensive operations
    Memory,
    /// I/O bound operations
    IO,
    /// Mixed workload
    Mixed,
    /// Real-time critical task
    RealTime,
    /// Background task
    Background,
}

/// Resource requirements for workloads
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResourceRequirements {
    /// CPU utilization (0.0 to 1.0)
    pub cpu_utilization: f64,
    /// Memory requirements (bytes)
    pub memory_bytes: usize,
    /// Cache requirements
    pub cache_requirements: CacheRequirements,
    /// Network bandwidth (bytes/second)
    pub network_bandwidth: u32,
}

/// Cache requirements
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CacheRequirements {
    /// L1 cache size needed
    pub l1_size: usize,
    /// L2 cache size needed
    pub l2_size: usize,
    /// Cache access pattern
    pub access_pattern: AccessPattern,
}

/// Memory access patterns
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AccessPattern {
    Sequential,
    Random,
    Temporal,
    Spatial,
    Mixed,
}

impl Default for AccessPattern {
    fn default() -> Self {
        AccessPattern::Mixed
    }
}

/// Workload execution states
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum WorkloadState {
    Pending,
    Scheduled,
    Running,
    Suspended,
    Completed,
    Failed,
}

/// Core state for scheduling
#[derive(Debug, Clone)]
pub struct CoreSchedulingState {
    /// Core ID
    pub core_id: usize,
    /// Current workload
    pub current_workload: Option<u64>,
    /// Workload queue
    pub workload_queue: VecDeque<u64>,
    /// Core utilization
    pub utilization: f64,
    /// Available resources
    pub available_resources: ResourceRequirements,
    /// Load metric
    pub load: f64,
    /// Last scheduling decision time
    pub last_scheduled: Instant,
}

/// Main core scheduler
pub struct CoreScheduler {
    /// Scheduling policy
    policy: SchedulingPolicy,
    /// Core states
    core_states: Vec<CoreSchedulingState>,
    /// All workloads
    workloads: HashMap<u64, CoreWorkload>,
    /// Global workload queue
    global_queue: VecDeque<u64>,
    /// Next workload ID
    next_workload_id: u64,
    /// Scheduling statistics
    stats: SchedulingStats,
    /// Time slice for round-robin (microseconds)
    #[allow(dead_code)]
    time_slice_us: u64,
}

/// Scheduling performance statistics
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SchedulingStats {
    /// Total workloads processed
    pub total_workloads: u64,
    /// Average wait time
    pub avg_wait_time: Duration,
    /// Average turnaround time
    pub avg_turnaround_time: Duration,
    /// Load balancing efficiency
    pub load_balance_efficiency: f64,
    /// Context switches
    pub context_switches: u64,
    /// Migration events
    pub migrations: u64,
}

impl CoreScheduler {
    /// Create a new core scheduler
    pub fn new(policy: SchedulingPolicy, num_cores: usize) -> Self {
        let mut core_states = Vec::new();
        for i in 0..num_cores {
            core_states.push(CoreSchedulingState {
                core_id: i,
                current_workload: None,
                workload_queue: VecDeque::new(),
                utilization: 0.0,
                available_resources: ResourceRequirements::default(),
                load: 0.0,
                last_scheduled: Instant::now(),
            });
        }

        Self {
            policy,
            core_states,
            workloads: HashMap::new(),
            global_queue: VecDeque::new(),
            next_workload_id: 1,
            stats: SchedulingStats::default(),
            time_slice_us: 10000, // 10ms default
        }
    }

    /// Add a new workload to the scheduler
    pub fn add_workload(
        &mut self,
        workload_type: WorkloadType,
        priority: u8,
        estimated_duration: Duration,
        resource_requirements: ResourceRequirements,
    ) -> u64 {
        let workload_id = self.next_workload_id;
        self.next_workload_id += 1;

        let workload = CoreWorkload {
            id: workload_id,
            assigned_core: None,
            priority,
            estimated_duration,
            workload_type,
            dependencies: Vec::new(),
            resource_requirements,
            state: WorkloadState::Pending,
            start_time: None,
            completion_time: None,
        };

        self.workloads.insert(workload_id, workload);
        self.global_queue.push_back(workload_id);

        workload_id
    }

    /// Schedule workloads to cores
    pub fn schedule(&mut self) -> Vec<(usize, u64)> {
        match self.policy {
            SchedulingPolicy::RoundRobin => self.schedule_round_robin(),
            SchedulingPolicy::Priority => self.schedule_priority(),
            SchedulingPolicy::LoadBalanced => self.schedule_load_balanced(),
            SchedulingPolicy::WorkStealing => self.schedule_work_stealing(),
            _ => Vec::new(),
        }
    }

    /// Round-robin scheduling
    fn schedule_round_robin(&mut self) -> Vec<(usize, u64)> {
        let mut assignments = Vec::new();

        for core_state in &mut self.core_states {
            if core_state.current_workload.is_none() && !self.global_queue.is_empty() {
                if let Some(workload_id) = self.global_queue.pop_front() {
                    if let Some(workload) = self.workloads.get_mut(&workload_id) {
                        workload.assigned_core = Some(core_state.core_id);
                        workload.state = WorkloadState::Scheduled;
                        workload.start_time = Some(Instant::now());

                        core_state.current_workload = Some(workload_id);
                        assignments.push((core_state.core_id, workload_id));
                    }
                }
            }
        }

        assignments
    }

    /// Priority-based scheduling
    fn schedule_priority(&mut self) -> Vec<(usize, u64)> {
        let mut assignments = Vec::new();

        // Sort workloads by priority
        let mut pending_workloads: Vec<u64> = self.global_queue.iter().cloned().collect();
        pending_workloads.sort_by(|&a, &b| {
            let priority_a = self.workloads.get(&a).map(|w| w.priority).unwrap_or(0);
            let priority_b = self.workloads.get(&b).map(|w| w.priority).unwrap_or(0);
            priority_b.cmp(&priority_a) // Higher priority first
        });

        for core_state in &mut self.core_states {
            if core_state.current_workload.is_none() && !pending_workloads.is_empty() {
                if let Some(workload_id) = pending_workloads.pop() {
                    if let Some(workload) = self.workloads.get_mut(&workload_id) {
                        workload.assigned_core = Some(core_state.core_id);
                        workload.state = WorkloadState::Scheduled;
                        workload.start_time = Some(Instant::now());

                        core_state.current_workload = Some(workload_id);
                        assignments.push((core_state.core_id, workload_id));

                        // Remove from global queue
                        self.global_queue.retain(|&id| id != workload_id);
                    }
                }
            }
        }

        assignments
    }

    /// Load-balanced scheduling
    fn schedule_load_balanced(&mut self) -> Vec<(usize, u64)> {
        let mut assignments = Vec::new();

        while !self.global_queue.is_empty() {
            // Find least loaded core
            let least_loaded_core = self
                .core_states
                .iter()
                .enumerate()
                .filter(|(_, state)| state.current_workload.is_none())
                .min_by(|(_, a), (_, b)| a.load.partial_cmp(&b.load).unwrap())
                .map(|(idx, _)| idx);

            if let Some(core_idx) = least_loaded_core {
                if let Some(workload_id) = self.global_queue.pop_front() {
                    if let Some(workload) = self.workloads.get_mut(&workload_id) {
                        workload.assigned_core = Some(core_idx);
                        workload.state = WorkloadState::Scheduled;
                        workload.start_time = Some(Instant::now());

                        self.core_states[core_idx].current_workload = Some(workload_id);
                        self.core_states[core_idx].load +=
                            workload.resource_requirements.cpu_utilization;

                        assignments.push((core_idx, workload_id));
                    }
                }
            } else {
                break; // No available cores
            }
        }

        assignments
    }

    /// Work-stealing scheduling
    fn schedule_work_stealing(&mut self) -> Vec<(usize, u64)> {
        let mut assignments = Vec::new();

        // First, distribute from global queue
        assignments.extend(self.schedule_round_robin());

        // Then, attempt work stealing
        for i in 0..self.core_states.len() {
            if self.core_states[i].current_workload.is_none() {
                // Find a core with multiple workloads
                for j in 0..self.core_states.len() {
                    if i != j && self.core_states[j].workload_queue.len() > 1 {
                        if let Some(stolen_workload) = self.core_states[j].workload_queue.pop_back()
                        {
                            if let Some(workload) = self.workloads.get_mut(&stolen_workload) {
                                workload.assigned_core = Some(i);
                                self.core_states[i].current_workload = Some(stolen_workload);
                                assignments.push((i, stolen_workload));
                                self.stats.migrations += 1;
                                break;
                            }
                        }
                    }
                }
            }
        }

        assignments
    }

    /// Complete a workload
    pub fn complete_workload(&mut self, core_id: usize, workload_id: u64) -> bool {
        if let Some(workload) = self.workloads.get_mut(&workload_id) {
            workload.state = WorkloadState::Completed;
            workload.completion_time = Some(Instant::now());

            if core_id < self.core_states.len() {
                self.core_states[core_id].current_workload = None;
                self.core_states[core_id].load = 0.0; // Reset load
            }

            self.stats.total_workloads += 1;
            true
        } else {
            false
        }
    }

    /// Update core utilization
    pub fn update_core_utilization(&mut self, core_id: usize, utilization: f64) {
        if core_id < self.core_states.len() {
            self.core_states[core_id].utilization = utilization;
        }
    }

    /// Get scheduling statistics
    pub fn get_stats(&self) -> &SchedulingStats {
        &self.stats
    }

    /// Reset scheduling statistics
    pub fn reset_stats(&mut self) {
        self.stats = SchedulingStats::default();
    }

    /// Get core states
    pub fn get_core_states(&self) -> &[CoreSchedulingState] {
        &self.core_states
    }

    /// Get workload by ID
    pub fn get_workload(&self, workload_id: u64) -> Option<&CoreWorkload> {
        self.workloads.get(&workload_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scheduler_creation() {
        let scheduler = CoreScheduler::new(SchedulingPolicy::RoundRobin, 4);
        assert_eq!(scheduler.core_states.len(), 4);
        assert_eq!(scheduler.policy, SchedulingPolicy::RoundRobin);
    }

    #[test]
    fn test_workload_addition() {
        let mut scheduler = CoreScheduler::new(SchedulingPolicy::RoundRobin, 2);

        let workload_id = scheduler.add_workload(
            WorkloadType::Compute,
            5,
            Duration::from_millis(100),
            ResourceRequirements::default(),
        );

        assert_eq!(workload_id, 1);
        assert_eq!(scheduler.workloads.len(), 1);
        assert_eq!(scheduler.global_queue.len(), 1);
    }

    #[test]
    fn test_round_robin_scheduling() {
        let mut scheduler = CoreScheduler::new(SchedulingPolicy::RoundRobin, 2);

        // Add two workloads
        scheduler.add_workload(
            WorkloadType::Compute,
            1,
            Duration::from_millis(100),
            ResourceRequirements::default(),
        );
        scheduler.add_workload(
            WorkloadType::Memory,
            2,
            Duration::from_millis(200),
            ResourceRequirements::default(),
        );

        let assignments = scheduler.schedule();
        assert_eq!(assignments.len(), 2);
        assert_eq!(assignments[0].0, 0); // First core
        assert_eq!(assignments[1].0, 1); // Second core
    }

    #[test]
    fn test_workload_completion() {
        let mut scheduler = CoreScheduler::new(SchedulingPolicy::RoundRobin, 1);

        let workload_id = scheduler.add_workload(
            WorkloadType::Compute,
            1,
            Duration::from_millis(100),
            ResourceRequirements::default(),
        );

        let assignments = scheduler.schedule();
        assert_eq!(assignments.len(), 1);

        let success = scheduler.complete_workload(0, workload_id);
        assert!(success);
        assert_eq!(scheduler.stats.total_workloads, 1);
    }
}
