// # Breakpoint Manager
//
// This module implements comprehensive breakpoint management for the interactive debugger,
// including standard breakpoints, conditional breakpoints, and watchpoints.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Types of breakpoint conditions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BreakCondition {
    /// Always break (unconditional)
    Always,
    /// Break when register equals value
    RegisterEquals(String, u32),
    /// Break when register not equals value
    RegisterNotEquals(String, u32),
    /// Break when register greater than value
    RegisterGreaterThan(String, u32),
    /// Break when register less than value
    RegisterLessThan(String, u32),
    /// Break when memory location equals value
    MemoryEquals(u32, u32),
    /// Break when memory location not equals value
    MemoryNotEquals(u32, u32),
    /// Break after N instruction executions
    InstructionCount(u32),
    /// Break after N cycles
    CycleCount(u32),
    /// Break on cache hit for specific address
    CacheHit(u32),
    /// Break on cache miss for specific address
    CacheMiss(u32),
    /// Break on pipeline stall
    PipelineStall,
    /// Break on branch misprediction
    BranchMisprediction,
    /// Custom condition with expression string
    Custom(String),
}

impl BreakCondition {
    /// Evaluate the condition against current simulator state
    pub fn evaluate(&self, state: &dyn SimulatorState) -> bool {
        match self {
            BreakCondition::Always => true,
            BreakCondition::RegisterEquals(reg, value) => {
                state.get_register_value(reg).map_or(false, |v| v == *value)
            },
            BreakCondition::RegisterNotEquals(reg, value) => {
                state.get_register_value(reg).map_or(false, |v| v != *value)
            },
            BreakCondition::RegisterGreaterThan(reg, value) => {
                state.get_register_value(reg).map_or(false, |v| v > *value)
            },
            BreakCondition::RegisterLessThan(reg, value) => {
                state.get_register_value(reg).map_or(false, |v| v < *value)
            },
            BreakCondition::MemoryEquals(addr, value) => {
                state.get_memory_value(*addr).map_or(false, |v| v == *value)
            },
            BreakCondition::MemoryNotEquals(addr, value) => {
                state.get_memory_value(*addr).map_or(false, |v| v != *value)
            },
            BreakCondition::InstructionCount(count) => state.instruction_count() >= *count,
            BreakCondition::CycleCount(count) => state.cycle_count() >= *count,
            BreakCondition::CacheHit(addr) => state
                .last_cache_access()
                .map_or(false, |(access_addr, hit)| access_addr == *addr && hit),
            BreakCondition::CacheMiss(addr) => state
                .last_cache_access()
                .map_or(false, |(access_addr, hit)| access_addr == *addr && !hit),
            BreakCondition::PipelineStall => state.pipeline_stalled(),
            BreakCondition::BranchMisprediction => state.branch_mispredicted(),
            BreakCondition::Custom(expr) => {
                // For now, return false. In a full implementation, this would
                // parse and evaluate the custom expression
                log::warn!("Custom condition evaluation not implemented: {}", expr);
                false
            },
        }
    }
}

/// Standard breakpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Breakpoint {
    /// Memory address of the breakpoint
    pub address: u32,
    /// Whether the breakpoint is enabled
    pub enabled: bool,
    /// Number of times this breakpoint has been hit
    pub hit_count: u32,
    /// Optional condition for conditional breakpoint
    pub condition: Option<BreakCondition>,
    /// Commands to execute when breakpoint is hit
    pub commands: Vec<String>,
    /// Temporary breakpoint (removed after first hit)
    pub temporary: bool,
    /// Ignore count (skip first N hits)
    pub ignore_count: u32,
    /// Current ignore counter
    pub ignore_counter: u32,
}

impl Breakpoint {
    /// Create a new unconditional breakpoint
    pub fn new(address: u32) -> Self {
        Self {
            address,
            enabled: true,
            hit_count: 0,
            condition: None,
            commands: Vec::new(),
            temporary: false,
            ignore_count: 0,
            ignore_counter: 0,
        }
    }

    /// Create a new conditional breakpoint
    pub fn new_conditional(address: u32, condition: BreakCondition) -> Self {
        Self {
            address,
            enabled: true,
            hit_count: 0,
            condition: Some(condition),
            commands: Vec::new(),
            temporary: false,
            ignore_count: 0,
            ignore_counter: 0,
        }
    }

    /// Create a temporary breakpoint
    pub fn new_temporary(address: u32) -> Self {
        Self {
            address,
            enabled: true,
            hit_count: 0,
            condition: None,
            commands: Vec::new(),
            temporary: true,
            ignore_count: 0,
            ignore_counter: 0,
        }
    }

    /// Check if this breakpoint should trigger for current state
    pub fn should_break(&mut self, pc: u32, state: &dyn SimulatorState) -> bool {
        if !self.enabled || pc != self.address {
            return false;
        }

        // Check ignore count
        if self.ignore_counter < self.ignore_count {
            self.ignore_counter += 1;
            return false;
        }

        // Check condition if present
        if let Some(ref condition) = self.condition {
            if !condition.evaluate(state) {
                return false;
            }
        }

        // Breakpoint should trigger
        self.hit_count += 1;
        true
    }

    /// Reset hit count and ignore counter
    pub fn reset(&mut self) {
        self.hit_count = 0;
        self.ignore_counter = 0;
    }
}

/// Watchpoint for monitoring memory or register changes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Watchpoint {
    /// Unique ID for the watchpoint
    pub id: u32,
    /// Target being watched (register name or memory address)
    pub target: WatchTarget,
    /// Type of watch (read, write, or both)
    pub watch_type: WatchType,
    /// Condition for triggering
    pub condition: BreakCondition,
    /// Whether the watchpoint is enabled
    pub enabled: bool,
    /// Number of times triggered
    pub hit_count: u32,
    /// Previous value (for change detection)
    pub previous_value: Option<u32>,
}

/// Target for watchpoint
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum WatchTarget {
    /// Watch a register
    Register(String),
    /// Watch a memory address
    Memory(u32),
    /// Watch a range of memory addresses
    MemoryRange(u32, u32),
}

/// Type of memory access to watch
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum WatchType {
    /// Watch for read access
    Read,
    /// Watch for write access
    Write,
    /// Watch for any access (read or write)
    ReadWrite,
}

/// Simulator state interface for breakpoint evaluation
pub trait SimulatorState {
    /// Get register value by name
    fn get_register_value(&self, register: &str) -> Option<u32>;

    /// Get memory value at address
    fn get_memory_value(&self, address: u32) -> Option<u32>;

    /// Get current instruction count
    fn instruction_count(&self) -> u32;

    /// Get current cycle count
    fn cycle_count(&self) -> u32;

    /// Get last cache access info (address, was_hit)
    fn last_cache_access(&self) -> Option<(u32, bool)>;

    /// Check if pipeline is currently stalled
    fn pipeline_stalled(&self) -> bool;

    /// Check if last branch was mispredicted
    fn branch_mispredicted(&self) -> bool;
}

/// Default simulator state implementation
#[derive(Debug, Default)]
pub struct DefaultSimulatorState {
    pub registers: HashMap<String, u32>,
    pub memory: HashMap<u32, u32>,
    pub instruction_count: u32,
    pub cycle_count: u32,
    pub last_cache_access: Option<(u32, bool)>,
    pub pipeline_stalled: bool,
    pub branch_mispredicted: bool,
}

impl SimulatorState for DefaultSimulatorState {
    fn get_register_value(&self, register: &str) -> Option<u32> {
        self.registers.get(register).copied()
    }

    fn get_memory_value(&self, address: u32) -> Option<u32> {
        self.memory.get(&address).copied()
    }

    fn instruction_count(&self) -> u32 {
        self.instruction_count
    }

    fn cycle_count(&self) -> u32 {
        self.cycle_count
    }

    fn last_cache_access(&self) -> Option<(u32, bool)> {
        self.last_cache_access
    }

    fn pipeline_stalled(&self) -> bool {
        self.pipeline_stalled
    }

    fn branch_mispredicted(&self) -> bool {
        self.branch_mispredicted
    }
}

/// Main breakpoint manager
pub struct BreakpointManager {
    /// Map of address to breakpoint
    breakpoints: HashMap<u32, Breakpoint>,
    /// Set of disabled breakpoint addresses
    disabled_breakpoints: HashSet<u32>,
    /// Active watchpoints
    watchpoints: HashMap<u32, Watchpoint>,
    /// Next watchpoint ID
    next_watchpoint_id: u32,
    /// Global enable/disable flag
    enabled: bool,
}

impl BreakpointManager {
    /// Create a new breakpoint manager
    pub fn new() -> Self {
        Self {
            breakpoints: HashMap::new(),
            disabled_breakpoints: HashSet::new(),
            watchpoints: HashMap::new(),
            next_watchpoint_id: 1,
            enabled: true,
        }
    }

    /// Add a breakpoint at the specified address
    pub fn add_breakpoint(&mut self, address: u32) -> Result<(), String> {
        if self.breakpoints.contains_key(&address) {
            return Err(format!(
                "Breakpoint already exists at address 0x{:08x}",
                address
            ));
        }

        let breakpoint = Breakpoint::new(address);
        self.breakpoints.insert(address, breakpoint);
        log::info!("Breakpoint added at address 0x{:08x}", address);
        Ok(())
    }

    /// Add a conditional breakpoint
    pub fn add_conditional_breakpoint(
        &mut self,
        address: u32,
        condition: BreakCondition,
    ) -> Result<(), String> {
        if self.breakpoints.contains_key(&address) {
            return Err(format!(
                "Breakpoint already exists at address 0x{:08x}",
                address
            ));
        }

        let breakpoint = Breakpoint::new_conditional(address, condition);
        self.breakpoints.insert(address, breakpoint);
        log::info!("Conditional breakpoint added at address 0x{:08x}", address);
        Ok(())
    }

    /// Add a temporary breakpoint
    pub fn add_temporary_breakpoint(&mut self, address: u32) -> Result<(), String> {
        let breakpoint = Breakpoint::new_temporary(address);
        self.breakpoints.insert(address, breakpoint);
        log::info!("Temporary breakpoint added at address 0x{:08x}", address);
        Ok(())
    }

    /// Remove a breakpoint
    pub fn remove_breakpoint(&mut self, address: u32) -> bool {
        if self.breakpoints.remove(&address).is_some() {
            self.disabled_breakpoints.remove(&address);
            log::info!("Breakpoint removed from address 0x{:08x}", address);
            true
        } else {
            false
        }
    }

    /// Enable a breakpoint
    pub fn enable_breakpoint(&mut self, address: u32) -> bool {
        if let Some(breakpoint) = self.breakpoints.get_mut(&address) {
            breakpoint.enabled = true;
            self.disabled_breakpoints.remove(&address);
            log::info!("Breakpoint enabled at address 0x{:08x}", address);
            true
        } else {
            false
        }
    }

    /// Disable a breakpoint
    pub fn disable_breakpoint(&mut self, address: u32) -> bool {
        if let Some(breakpoint) = self.breakpoints.get_mut(&address) {
            breakpoint.enabled = false;
            self.disabled_breakpoints.insert(address);
            log::info!("Breakpoint disabled at address 0x{:08x}", address);
            true
        } else {
            false
        }
    }

    /// Add a watchpoint
    pub fn add_watchpoint(
        &mut self,
        target: WatchTarget,
        watch_type: WatchType,
        condition: BreakCondition,
    ) -> u32 {
        let id = self.next_watchpoint_id;
        self.next_watchpoint_id += 1;

        let watchpoint = Watchpoint {
            id,
            target,
            watch_type,
            condition,
            enabled: true,
            hit_count: 0,
            previous_value: None,
        };

        self.watchpoints.insert(id, watchpoint);
        log::info!("Watchpoint {} added", id);
        id
    }

    /// Remove a watchpoint
    pub fn remove_watchpoint(&mut self, id: u32) -> bool {
        if self.watchpoints.remove(&id).is_some() {
            log::info!("Watchpoint {} removed", id);
            true
        } else {
            false
        }
    }

    /// Check if execution should break at current PC and state
    pub fn check_breakpoint(&mut self, pc: u32, state: &dyn SimulatorState) -> bool {
        if !self.enabled {
            return false;
        }

        // Check standard breakpoints
        if let Some(breakpoint) = self.breakpoints.get_mut(&pc) {
            if breakpoint.should_break(pc, state) {
                // Remove temporary breakpoints after they trigger
                if breakpoint.temporary {
                    self.breakpoints.remove(&pc);
                }
                return true;
            }
        }

        // Check watchpoints (this would need memory access tracking)
        self.check_watchpoints(state)
    }

    /// Check watchpoints for current state
    fn check_watchpoints(&mut self, state: &dyn SimulatorState) -> bool {
        for watchpoint in self.watchpoints.values_mut() {
            if !watchpoint.enabled {
                continue;
            }

            let current_value = match &watchpoint.target {
                WatchTarget::Register(reg) => state.get_register_value(reg),
                WatchTarget::Memory(addr) => state.get_memory_value(*addr),
                WatchTarget::MemoryRange(start, end) => {
                    // For range, check if any value in range matches condition
                    for addr in *start..=*end {
                        if let Some(_value) = state.get_memory_value(addr) {
                            if watchpoint.condition.evaluate(state) {
                                watchpoint.hit_count += 1;
                                return true;
                            }
                        }
                    }
                    continue;
                },
            };

            if let Some(value) = current_value {
                // Check if value changed (for change-based conditions)
                let value_changed = watchpoint.previous_value.map_or(true, |prev| prev != value);

                if value_changed && watchpoint.condition.evaluate(state) {
                    watchpoint.hit_count += 1;
                    watchpoint.previous_value = Some(value);
                    return true;
                }

                watchpoint.previous_value = Some(value);
            }
        }

        false
    }

    /// List all breakpoints
    pub fn list_breakpoints(&self) -> Vec<&Breakpoint> {
        self.breakpoints.values().collect()
    }

    /// List all watchpoints
    pub fn list_watchpoints(&self) -> Vec<&Watchpoint> {
        self.watchpoints.values().collect()
    }

    /// Clear all breakpoints
    pub fn clear_all_breakpoints(&mut self) {
        self.breakpoints.clear();
        self.disabled_breakpoints.clear();
        log::info!("All breakpoints cleared");
    }

    /// Clear all watchpoints
    pub fn clear_all_watchpoints(&mut self) {
        self.watchpoints.clear();
        log::info!("All watchpoints cleared");
    }

    /// Enable/disable all breakpoints
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        log::info!(
            "Breakpoint manager {}",
            if enabled { "enabled" } else { "disabled" }
        );
    }

    /// Get breakpoint count
    pub fn breakpoint_count(&self) -> usize {
        self.breakpoints.len()
    }

    /// Get watchpoint count
    pub fn watchpoint_count(&self) -> usize {
        self.watchpoints.len()
    }

    /// Reset all hit counts
    pub fn reset_hit_counts(&mut self) {
        for breakpoint in self.breakpoints.values_mut() {
            breakpoint.reset();
        }
        for watchpoint in self.watchpoints.values_mut() {
            watchpoint.hit_count = 0;
            watchpoint.previous_value = None;
        }
        log::info!("All hit counts reset");
    }
}

impl Default for BreakpointManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_state() -> DefaultSimulatorState {
        let mut state = DefaultSimulatorState::default();
        state.registers.insert("$t0".to_string(), 42);
        state.registers.insert("$t1".to_string(), 100);
        state.memory.insert(0x1000, 0xDEADBEEF);
        state.instruction_count = 50;
        state.cycle_count = 75;
        state
    }

    #[test]
    fn test_breakpoint_creation() {
        let mut manager = BreakpointManager::new();

        assert!(manager.add_breakpoint(0x1000).is_ok());
        assert_eq!(manager.breakpoint_count(), 1);

        // Should fail to add duplicate
        assert!(manager.add_breakpoint(0x1000).is_err());
    }

    #[test]
    fn test_conditional_breakpoint() {
        let mut manager = BreakpointManager::new();
        let condition = BreakCondition::RegisterEquals("$t0".to_string(), 42);

        assert!(manager
            .add_conditional_breakpoint(0x1000, condition)
            .is_ok());

        let state = create_test_state();
        assert!(manager.check_breakpoint(0x1000, &state));
    }

    #[test]
    fn test_breakpoint_enable_disable() {
        let mut manager = BreakpointManager::new();
        manager.add_breakpoint(0x1000).unwrap();

        let state = create_test_state();
        assert!(manager.check_breakpoint(0x1000, &state));

        manager.disable_breakpoint(0x1000);
        assert!(!manager.check_breakpoint(0x1000, &state));

        manager.enable_breakpoint(0x1000);
        assert!(manager.check_breakpoint(0x1000, &state));
    }

    #[test]
    fn test_temporary_breakpoint() {
        let mut manager = BreakpointManager::new();
        manager.add_temporary_breakpoint(0x1000).unwrap();

        let state = create_test_state();
        assert!(manager.check_breakpoint(0x1000, &state));

        // Should be removed after first hit
        assert_eq!(manager.breakpoint_count(), 0);
    }

    #[test]
    fn test_watchpoint() {
        let mut manager = BreakpointManager::new();
        let target = WatchTarget::Register("$t0".to_string());
        let condition = BreakCondition::RegisterEquals("$t0".to_string(), 42);

        let id = manager.add_watchpoint(target, WatchType::ReadWrite, condition);
        assert_eq!(manager.watchpoint_count(), 1);

        assert!(manager.remove_watchpoint(id));
        assert_eq!(manager.watchpoint_count(), 0);
    }

    #[test]
    fn test_break_conditions() {
        let state = create_test_state();

        let reg_equals = BreakCondition::RegisterEquals("$t0".to_string(), 42);
        assert!(reg_equals.evaluate(&state));

        let reg_not_equals = BreakCondition::RegisterEquals("$t0".to_string(), 43);
        assert!(!reg_not_equals.evaluate(&state));

        let mem_equals = BreakCondition::MemoryEquals(0x1000, 0xDEADBEEF);
        assert!(mem_equals.evaluate(&state));

        let inst_count = BreakCondition::InstructionCount(25);
        assert!(inst_count.evaluate(&state));
    }
}
