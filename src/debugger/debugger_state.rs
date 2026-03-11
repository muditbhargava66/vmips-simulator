// # Debugger State Management
//
// This module manages the state of the interactive debugger, including execution state,
// performance counters, and call stack tracking.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Execution state of the debugger
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ExecutionState {
    /// Execution is running normally
    Running,
    /// Execution is paused (at breakpoint or by user)
    Paused,
    /// Single-stepping mode
    Stepping,
    /// Waiting for user input
    WaitingForInput,
    /// Execution has finished
    Finished,
    /// Error state
    Error(String),
}

/// Performance counters for debugging analysis
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PerformanceCounters {
    /// Total number of instructions executed
    pub instruction_count: u64,
    /// Total number of cycles executed (for timing simulation)
    pub cycle_count: u64,
    /// Number of cache hits
    pub cache_hits: u64,
    /// Number of cache misses
    pub cache_misses: u64,
    /// Number of branch predictions made
    pub branch_predictions: u64,
    /// Number of correct branch predictions
    pub branch_prediction_hits: u64,
    /// Number of pipeline stalls
    pub pipeline_stalls: u64,
    /// Number of memory accesses
    pub memory_accesses: u64,
    /// Time spent in debugging (nanoseconds)
    pub debug_time_ns: u64,
}

impl PerformanceCounters {
    /// Create new performance counters
    pub fn new() -> Self {
        Self::default()
    }

    /// Reset all counters to zero
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Calculate cache hit ratio
    pub fn cache_hit_ratio(&self) -> f64 {
        let total_accesses = self.cache_hits + self.cache_misses;
        if total_accesses == 0 {
            0.0
        } else {
            self.cache_hits as f64 / total_accesses as f64
        }
    }

    /// Calculate branch prediction accuracy
    pub fn branch_prediction_accuracy(&self) -> f64 {
        if self.branch_predictions == 0 {
            0.0
        } else {
            self.branch_prediction_hits as f64 / self.branch_predictions as f64
        }
    }

    /// Calculate instructions per cycle (IPC)
    pub fn instructions_per_cycle(&self) -> f64 {
        if self.cycle_count == 0 {
            0.0
        } else {
            self.instruction_count as f64 / self.cycle_count as f64
        }
    }
}

/// Call stack entry for tracking function calls
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallStackEntry {
    /// Program counter where function was called
    pub call_pc: u32,
    /// Return address for the function call
    pub return_address: u32,
    /// Function name (if available from debug symbols)
    pub function_name: Option<String>,
    /// Stack pointer at time of call
    pub stack_pointer: u32,
}

/// Main debugger state structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebuggerState {
    /// Current program counter
    pub current_pc: u32,
    /// Previous program counter
    pub previous_pc: u32,
    /// Current execution mode
    pub execution_mode: ExecutionState,
    /// Call stack for function call tracking
    pub call_stack: VecDeque<CallStackEntry>,
    /// Last executed instruction (machine code)
    pub last_instruction: Option<u32>,
    /// Performance counters
    pub performance_counters: PerformanceCounters,
    /// Timestamp when debugging session started
    pub session_start_time: std::time::SystemTime,
    /// Timestamp of last state update
    pub last_update_time: std::time::SystemTime,
    /// Number of breakpoints hit during session
    pub breakpoints_hit: u32,
    /// Current step count (for step debugging)
    pub step_count: u32,
    /// Whether automatic stepping is enabled
    pub auto_stepping: bool,
    /// Auto-step interval in milliseconds
    pub auto_step_interval_ms: u64,
}

impl DebuggerState {
    /// Create a new debugger state
    pub fn new() -> Self {
        let now = std::time::SystemTime::now();
        Self {
            current_pc: 0,
            previous_pc: 0,
            execution_mode: ExecutionState::Paused,
            call_stack: VecDeque::new(),
            last_instruction: None,
            performance_counters: PerformanceCounters::new(),
            session_start_time: now,
            last_update_time: now,
            breakpoints_hit: 0,
            step_count: 0,
            auto_stepping: false,
            auto_step_interval_ms: 100,
        }
    }

    /// Reset the debugger state
    pub fn reset(&mut self) {
        let now = std::time::SystemTime::now();
        self.current_pc = 0;
        self.previous_pc = 0;
        self.execution_mode = ExecutionState::Paused;
        self.call_stack.clear();
        self.last_instruction = None;
        self.performance_counters.reset();
        self.session_start_time = now;
        self.last_update_time = now;
        self.breakpoints_hit = 0;
        self.step_count = 0;
        self.auto_stepping = false;
    }

    /// Update the program counter and track execution
    pub fn update_pc(&mut self, new_pc: u32) {
        self.previous_pc = self.current_pc;
        self.current_pc = new_pc;
        self.last_update_time = std::time::SystemTime::now();

        // Check for function calls/returns based on PC changes
        self.update_call_stack(new_pc);
    }

    /// Update call stack based on program counter changes
    fn update_call_stack(&mut self, new_pc: u32) {
        // Simple heuristic: if PC jumps significantly forward, it might be a function call
        // If PC jumps significantly backward, it might be a return
        let pc_diff = new_pc as i64 - self.previous_pc as i64;

        // These are rough heuristics and would need refinement based on actual MIPS calling conventions
        if pc_diff > 1000 && pc_diff < 100000 {
            // Possible function call
            let entry = CallStackEntry {
                call_pc: self.previous_pc,
                return_address: self.previous_pc + 4, // Next instruction after call
                function_name: None,
                stack_pointer: 0, // Would need to get from simulator state
            };
            self.call_stack.push_back(entry);
        } else if pc_diff < -1000 && !self.call_stack.is_empty() {
            // Possible function return
            if let Some(last_call) = self.call_stack.back() {
                if new_pc == last_call.return_address {
                    self.call_stack.pop_back();
                }
            }
        }
    }

    /// Record a breakpoint hit
    pub fn breakpoint_hit(&mut self) {
        self.breakpoints_hit += 1;
        self.execution_mode = ExecutionState::Paused;
    }

    /// Start stepping mode
    pub fn start_stepping(&mut self) {
        self.execution_mode = ExecutionState::Stepping;
        self.step_count = 0;
    }

    /// Increment step counter
    pub fn increment_step(&mut self) {
        self.step_count += 1;
    }

    /// Start continuous execution
    pub fn start_running(&mut self) {
        self.execution_mode = ExecutionState::Running;
    }

    /// Pause execution
    pub fn pause(&mut self) {
        self.execution_mode = ExecutionState::Paused;
    }

    /// Set error state
    pub fn set_error(&mut self, error_message: String) {
        self.execution_mode = ExecutionState::Error(error_message);
    }

    /// Get session duration in seconds
    pub fn session_duration(&self) -> f64 {
        self.last_update_time
            .duration_since(self.session_start_time)
            .unwrap_or_default()
            .as_secs_f64()
    }

    /// Check if currently in stepping mode
    pub fn is_stepping(&self) -> bool {
        matches!(self.execution_mode, ExecutionState::Stepping)
    }

    /// Check if currently running
    pub fn is_running(&self) -> bool {
        matches!(self.execution_mode, ExecutionState::Running)
    }

    /// Check if currently paused
    pub fn is_paused(&self) -> bool {
        matches!(self.execution_mode, ExecutionState::Paused)
    }

    /// Check if in error state
    pub fn is_error(&self) -> bool {
        matches!(self.execution_mode, ExecutionState::Error(_))
    }

    /// Get call stack depth
    pub fn call_stack_depth(&self) -> usize {
        self.call_stack.len()
    }

    /// Get current call stack as a formatted string
    pub fn format_call_stack(&self) -> String {
        let mut result = String::from("Call Stack:\n");
        for (i, entry) in self.call_stack.iter().enumerate() {
            result.push_str(&format!(
                "  #{}: 0x{:08x} -> 0x{:08x}{}\n",
                i,
                entry.call_pc,
                entry.return_address,
                entry
                    .function_name
                    .as_ref()
                    .map(|name| format!(" ({})", name))
                    .unwrap_or_default()
            ));
        }
        if self.call_stack.is_empty() {
            result.push_str("  (empty)\n");
        }
        result
    }
}

impl Default for DebuggerState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_debugger_state_creation() {
        let state = DebuggerState::new();
        assert_eq!(state.current_pc, 0);
        assert_eq!(state.previous_pc, 0);
        assert!(state.is_paused());
        assert_eq!(state.call_stack_depth(), 0);
    }

    #[test]
    fn test_performance_counters() {
        let mut counters = PerformanceCounters::new();

        counters.cache_hits = 80;
        counters.cache_misses = 20;
        assert_eq!(counters.cache_hit_ratio(), 0.8);

        counters.branch_predictions = 100;
        counters.branch_prediction_hits = 85;
        assert_eq!(counters.branch_prediction_accuracy(), 0.85);

        counters.instruction_count = 1000;
        counters.cycle_count = 1200;
        assert_eq!(counters.instructions_per_cycle(), 1000.0 / 1200.0);
    }

    #[test]
    fn test_pc_update() {
        let mut state = DebuggerState::new();

        state.update_pc(0x1000);
        assert_eq!(state.current_pc, 0x1000);
        assert_eq!(state.previous_pc, 0);

        state.update_pc(0x1004);
        assert_eq!(state.current_pc, 0x1004);
        assert_eq!(state.previous_pc, 0x1000);
    }

    #[test]
    fn test_execution_state_transitions() {
        let mut state = DebuggerState::new();

        assert!(state.is_paused());

        state.start_running();
        assert!(state.is_running());

        state.start_stepping();
        assert!(state.is_stepping());

        state.pause();
        assert!(state.is_paused());

        state.set_error("Test error".to_string());
        assert!(state.is_error());
    }

    #[test]
    fn test_breakpoint_hit() {
        let mut state = DebuggerState::new();

        assert_eq!(state.breakpoints_hit, 0);

        state.breakpoint_hit();
        assert_eq!(state.breakpoints_hit, 1);
        assert!(state.is_paused());
    }
}
