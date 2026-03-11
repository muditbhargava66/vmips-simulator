// # Step Controller
//
// This module implements execution control for the interactive debugger,
// providing single-step, step-over, step-into, and step-out functionality.

use crate::debugger::debugger_state::DebuggerState;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Auto-step configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoStepConfig {
    /// Whether auto-stepping is enabled
    pub enabled: bool,
    /// Interval between steps in milliseconds
    pub interval_ms: u32,
    /// Maximum number of steps (None for unlimited)
    pub max_steps: Option<u32>,
}

/// Step execution modes
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StepMode {
    /// Manual stepping - execute one instruction at a time
    Manual,
    /// Step into function calls
    StepInto,
    /// Step over function calls (stay at same level)
    StepOver,
    /// Automatic stepping with specified interval
    Auto(Duration),
    /// Step until breakpoint is hit
    UntilBreakpoint,
    /// Step until specific condition is met
    UntilCondition(String),
    /// Step for a specific number of instructions
    Count(u32),
    /// Step for a specific amount of time
    Timed(Duration),
}

/// Step execution result
#[derive(Debug, Clone, PartialEq)]
pub enum StepResult {
    /// Step completed successfully
    Success {
        instructions_executed: u32,
        cycles_elapsed: u32,
        time_elapsed: Duration,
    },
    /// Step was interrupted by breakpoint
    BreakpointHit {
        instructions_executed: u32,
        breakpoint_address: u32,
    },
    /// Step was interrupted by watchpoint
    WatchpointHit {
        instructions_executed: u32,
        watchpoint_id: u32,
    },
    /// Step failed due to error
    Error(String),
    /// Step was cancelled by user
    Cancelled,
    /// Step completed but hit end of program
    ProgramEnd { instructions_executed: u32 },
}

/// Function call tracking for step-over/step-out
#[derive(Debug, Clone)]
#[allow(dead_code)] // Future feature - call stack tracking
struct CallFrame {
    /// Address where the call was made
    call_address: u32,
    /// Return address for the function
    return_address: u32,
    /// Stack depth at time of call
    stack_depth: u32,
    /// Function name if available
    function_name: Option<String>,
}

/// Step controller for managing execution flow
pub struct StepController {
    /// Current step mode
    current_mode: StepMode,
    /// Whether stepping is currently active
    active: bool,
    /// Call stack for tracking function calls
    call_stack: VecDeque<CallFrame>,
    /// Target address for step-over operations
    step_over_target: Option<u32>,
    /// Target stack depth for step-out operations
    step_out_target_depth: Option<u32>,
    /// Auto-step timer
    auto_step_timer: Option<Instant>,
    /// Step statistics
    total_steps: u32,
    total_instructions: u32,
    total_time: Duration,
    /// Debugger state reference
    debugger_state: Arc<Mutex<DebuggerState>>,
}

impl StepController {
    /// Create a new step controller
    pub fn new() -> Self {
        Self {
            current_mode: StepMode::Manual,
            active: false,
            call_stack: VecDeque::new(),
            step_over_target: None,
            step_out_target_depth: None,
            auto_step_timer: None,
            total_steps: 0,
            total_instructions: 0,
            total_time: Duration::default(),
            debugger_state: Arc::new(Mutex::new(DebuggerState::new())),
        }
    }

    /// Set the debugger state reference
    pub fn set_debugger_state(&mut self, state: Arc<Mutex<DebuggerState>>) {
        self.debugger_state = state;
    }

    /// Execute a single instruction step
    pub fn step_single(&mut self, count: u32) -> Result<StepResult, String> {
        if count == 0 {
            return Err("Step count must be greater than 0".to_string());
        }

        self.active = true;
        self.current_mode = if count == 1 {
            StepMode::Manual
        } else {
            StepMode::Count(count)
        };

        let start_time = Instant::now();
        let mut instructions_executed = 0;

        {
            let mut state = self.debugger_state.lock().unwrap();
            state.start_stepping();
        }

        // Execute the specified number of instructions
        for _ in 0..count {
            match self.execute_single_instruction() {
                Ok(continued) => {
                    instructions_executed += 1;
                    self.total_instructions += 1;

                    if !continued {
                        // Execution was interrupted
                        break;
                    }
                },
                Err(e) => {
                    self.active = false;
                    return Ok(StepResult::Error(e));
                },
            }
        }

        let elapsed = start_time.elapsed();
        self.total_time += elapsed;
        self.total_steps += 1;
        self.active = false;

        Ok(StepResult::Success {
            instructions_executed,
            cycles_elapsed: instructions_executed, // Simplified - in real implementation would track actual cycles
            time_elapsed: elapsed,
        })
    }

    /// Step over function calls (next instruction at same level)
    pub fn step_over(&mut self) -> Result<StepResult, String> {
        self.active = true;
        self.current_mode = StepMode::Manual;

        let start_time = Instant::now();
        let mut instructions_executed = 0;

        {
            let state = self.debugger_state.lock().unwrap();
            let current_pc = state.current_pc;

            // If current instruction is a function call, set target to next instruction
            if self.is_function_call(current_pc) {
                self.step_over_target = Some(current_pc + 4); // MIPS instruction size
            } else {
                // Just do a single step
                drop(state);
                return self.step_single(1);
            }
        }

        // Execute until we reach the target address or hit a breakpoint
        loop {
            match self.execute_single_instruction() {
                Ok(continued) => {
                    instructions_executed += 1;

                    if !continued {
                        // Interrupted by breakpoint
                        break;
                    }

                    // Check if we've reached the step-over target
                    let state = self.debugger_state.lock().unwrap();
                    if Some(state.current_pc) == self.step_over_target {
                        self.step_over_target = None;
                        break;
                    }
                },
                Err(e) => {
                    self.active = false;
                    self.step_over_target = None;
                    return Ok(StepResult::Error(e));
                },
            }

            // Safety check to prevent infinite loops
            if instructions_executed > 10000 {
                self.active = false;
                self.step_over_target = None;
                return Ok(StepResult::Error(
                    "Step over exceeded maximum instruction limit".to_string(),
                ));
            }
        }

        let elapsed = start_time.elapsed();
        self.total_time += elapsed;
        self.total_steps += 1;
        self.active = false;
        self.step_over_target = None;

        Ok(StepResult::Success {
            instructions_executed,
            cycles_elapsed: instructions_executed,
            time_elapsed: elapsed,
        })
    }

    /// Step into function calls
    pub fn step_into(&mut self) -> Result<StepResult, String> {
        // Step into is essentially a single step - we don't skip function calls
        self.step_single(1)
    }

    /// Step out of current function
    pub fn step_out(&mut self) -> Result<StepResult, String> {
        self.active = true;
        self.current_mode = StepMode::Manual;

        let current_depth = self.call_stack.len() as u32;
        if current_depth == 0 {
            return Err("Not currently in a function call".to_string());
        }

        self.step_out_target_depth = Some(current_depth - 1);

        let start_time = Instant::now();
        let mut instructions_executed = 0;

        // Execute until we return to the calling function
        loop {
            match self.execute_single_instruction() {
                Ok(continued) => {
                    instructions_executed += 1;

                    if !continued {
                        // Interrupted by breakpoint
                        break;
                    }

                    // Check if we've returned to the target call depth
                    if (self.call_stack.len() as u32) <= self.step_out_target_depth.unwrap_or(0) {
                        self.step_out_target_depth = None;
                        break;
                    }
                },
                Err(e) => {
                    self.active = false;
                    self.step_out_target_depth = None;
                    return Ok(StepResult::Error(e));
                },
            }

            // Safety check
            if instructions_executed > 100000 {
                self.active = false;
                self.step_out_target_depth = None;
                return Ok(StepResult::Error(
                    "Step out exceeded maximum instruction limit".to_string(),
                ));
            }
        }

        let elapsed = start_time.elapsed();
        self.total_time += elapsed;
        self.total_steps += 1;
        self.active = false;
        self.step_out_target_depth = None;

        Ok(StepResult::Success {
            instructions_executed,
            cycles_elapsed: instructions_executed,
            time_elapsed: elapsed,
        })
    }

    /// Continue execution until breakpoint or end
    pub fn continue_execution(&mut self) -> Result<StepResult, String> {
        self.active = true;
        self.current_mode = StepMode::UntilBreakpoint;

        let start_time = Instant::now();
        let mut instructions_executed = 0;

        {
            let mut state = self.debugger_state.lock().unwrap();
            state.start_running();
        }

        // Execute until breakpoint or program end
        loop {
            match self.execute_single_instruction() {
                Ok(continued) => {
                    instructions_executed += 1;

                    if !continued {
                        // Execution was interrupted (likely by breakpoint)
                        let state = self.debugger_state.lock().unwrap();
                        let elapsed = start_time.elapsed();
                        self.total_time += elapsed;
                        self.active = false;

                        return Ok(StepResult::BreakpointHit {
                            instructions_executed,
                            breakpoint_address: state.current_pc,
                        });
                    }
                },
                Err(e) => {
                    self.active = false;
                    if e.contains("end of program") || e.contains("halt") {
                        return Ok(StepResult::ProgramEnd {
                            instructions_executed,
                        });
                    } else {
                        return Ok(StepResult::Error(e));
                    }
                },
            }

            // Check for user cancellation periodically
            if instructions_executed % 1000 == 0 {
                // In a real implementation, this would check for user input or cancellation signals
                // For now, just continue
            }
        }
    }

    /// Set automatic stepping mode
    pub fn set_auto_step(&mut self, enabled: bool, interval: Option<Duration>) {
        if enabled {
            let step_interval = interval.unwrap_or(Duration::from_millis(100));
            self.current_mode = StepMode::Auto(step_interval);
            self.auto_step_timer = Some(Instant::now());
        } else {
            self.current_mode = StepMode::Manual;
            self.auto_step_timer = None;
        }
    }

    /// Check if auto-step timer has elapsed
    pub fn should_auto_step(&mut self) -> bool {
        if let StepMode::Auto(interval) = &self.current_mode {
            if let Some(timer) = self.auto_step_timer {
                if timer.elapsed() >= *interval {
                    self.auto_step_timer = Some(Instant::now());
                    return true;
                }
            }
        }
        false
    }

    /// Stop current stepping operation
    pub fn stop(&mut self) {
        self.active = false;
        self.step_over_target = None;
        self.step_out_target_depth = None;
        self.auto_step_timer = None;

        let mut state = self.debugger_state.lock().unwrap();
        state.pause();
    }

    /// Reset step controller state
    pub fn reset(&mut self) {
        self.stop();
        self.call_stack.clear();
        self.total_steps = 0;
        self.total_instructions = 0;
        self.total_time = Duration::default();
    }

    /// Get step statistics
    pub fn get_statistics(&self) -> StepStatistics {
        StepStatistics {
            total_steps: self.total_steps,
            total_instructions: self.total_instructions,
            total_time: self.total_time,
            average_instructions_per_step: if self.total_steps > 0 {
                self.total_instructions as f64 / self.total_steps as f64
            } else {
                0.0
            },
            call_stack_depth: self.call_stack.len(),
            is_active: self.active,
            current_mode: self.current_mode.clone(),
        }
    }

    /// Execute a single instruction (this would interface with the actual simulator)
    fn execute_single_instruction(&mut self) -> Result<bool, String> {
        // This is a placeholder implementation
        // In the real implementation, this would:
        // 1. Get current PC from debugger state
        // 2. Execute one instruction through the simulator
        // 3. Update call stack if instruction is call/return
        // 4. Check for breakpoints
        // 5. Update debugger state
        // 6. Return whether execution should continue

        let current_pc = {
            let mut state = self.debugger_state.lock().unwrap();

            // Simulate instruction execution
            let current_pc = state.current_pc;

            // Update PC (simplified - real implementation would decode instruction)
            state.update_pc(current_pc + 4);
            state.increment_step();

            current_pc
        }; // Release the mutex guard here

        // Simulate call stack tracking (now without holding the mutex)
        self.update_call_stack(current_pc, current_pc + 4);

        // Check if this is a halt instruction or end of program
        if current_pc >= 0x10000000 {
            // Arbitrary end condition
            return Err("End of program reached".to_string());
        }

        // Simulate occasional breakpoint hits for testing
        if current_pc % 1000 == 0 && current_pc != 0 {
            let mut state = self.debugger_state.lock().unwrap();
            state.breakpoint_hit();
            return Ok(false); // Execution interrupted
        }

        Ok(true) // Continue execution
    }

    /// Check if instruction at given address is a function call
    fn is_function_call(&self, address: u32) -> bool {
        // This is a simplified implementation
        // In reality, this would decode the instruction and check if it's a JAL or JALR
        // For now, we'll use a simple heuristic
        (address % 16) == 0 // Every 16th instruction is considered a call
    }

    /// Update call stack based on instruction execution
    fn update_call_stack(&mut self, current_pc: u32, next_pc: u32) {
        // Simplified call stack tracking
        // In real implementation, this would decode instructions

        let pc_diff = next_pc as i64 - current_pc as i64;

        // If PC jumps significantly forward, might be a function call
        if pc_diff > 100 && pc_diff < 10000 {
            let frame = CallFrame {
                call_address: current_pc,
                return_address: current_pc + 4,
                stack_depth: self.call_stack.len() as u32,
                function_name: None,
            };
            self.call_stack.push_back(frame);
        }
        // If PC jumps back to a previous return address, might be a return
        else if let Some(frame) = self.call_stack.back() {
            if next_pc == frame.return_address {
                self.call_stack.pop_back();
            }
        }
    }

    /// Set the current step mode
    pub fn set_step_mode(&mut self, mode: StepMode) {
        self.current_mode = mode;
    }

    /// Get current step mode (alias for get_mode for compatibility)
    pub fn get_current_mode(&self) -> &StepMode {
        &self.current_mode
    }

    /// Check if should step given current and next PC
    pub fn should_step(&mut self, _current_pc: u32, _next_pc: u32) -> bool {
        match self.current_mode {
            StepMode::Manual | StepMode::StepInto | StepMode::StepOver => true,
            StepMode::Auto(_) => self.should_auto_step(),
            _ => false,
        }
    }

    /// Execute a step (for compatibility with tests)
    pub fn execute_step(&mut self) {
        self.total_steps += 1;
        self.total_instructions += 1;
    }

    /// Get total step count
    pub fn get_step_count(&self) -> u32 {
        self.total_steps
    }

    /// Configure auto-stepping with config struct
    pub fn configure_auto_step(&mut self, config: AutoStepConfig) {
        if config.enabled {
            let interval = Duration::from_millis(config.interval_ms as u64);
            self.set_auto_step(true, Some(interval));
        } else {
            self.set_auto_step(false, None);
        }
    }

    /// Check if auto-stepping is enabled
    pub fn is_auto_stepping(&self) -> bool {
        matches!(self.current_mode, StepMode::Auto(_))
    }

    /// Stop auto-stepping
    pub fn stop_auto_stepping(&mut self) {
        self.current_mode = StepMode::Manual;
        self.auto_step_timer = None;
    }

    /// Check if currently stepping
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Get current step mode
    pub fn get_mode(&self) -> &StepMode {
        &self.current_mode
    }

    /// Get current call stack depth
    pub fn call_stack_depth(&self) -> usize {
        self.call_stack.len()
    }
}

/// Step execution statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepStatistics {
    pub total_steps: u32,
    pub total_instructions: u32,
    pub total_time: Duration,
    pub average_instructions_per_step: f64,
    pub call_stack_depth: usize,
    pub is_active: bool,
    pub current_mode: StepMode,
}

impl Default for StepController {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_step_controller_creation() {
        let controller = StepController::new();
        assert!(!controller.is_active());
        assert_eq!(controller.call_stack_depth(), 0);
        assert_eq!(*controller.get_mode(), StepMode::Manual);
    }

    #[test]
    fn test_single_step() {
        let mut controller = StepController::new();

        let result = controller.step_single(1);
        assert!(result.is_ok());

        if let Ok(StepResult::Success {
            instructions_executed,
            ..
        }) = result
        {
            assert_eq!(instructions_executed, 1);
        } else {
            panic!("Expected successful step result");
        }
    }

    #[test]
    fn test_multi_step() {
        let mut controller = StepController::new();

        let result = controller.step_single(5);
        assert!(result.is_ok());

        if let Ok(StepResult::Success {
            instructions_executed,
            ..
        }) = result
        {
            assert_eq!(instructions_executed, 5);
        } else {
            panic!("Expected successful step result");
        }
    }

    #[test]
    fn test_step_statistics() {
        let mut controller = StepController::new();

        let stats_before = controller.get_statistics();
        assert_eq!(stats_before.total_steps, 0);
        assert_eq!(stats_before.total_instructions, 0);

        controller.step_single(3).unwrap();

        let stats_after = controller.get_statistics();
        assert_eq!(stats_after.total_steps, 1);
        assert_eq!(stats_after.total_instructions, 3);
        assert_eq!(stats_after.average_instructions_per_step, 3.0);
    }

    #[test]
    fn test_auto_step_timer() {
        let mut controller = StepController::new();

        // Enable auto-step with 1ms interval
        controller.set_auto_step(true, Some(Duration::from_millis(1)));

        // Should not trigger immediately
        assert!(!controller.should_auto_step());

        // Wait a bit and check again
        std::thread::sleep(Duration::from_millis(2));
        assert!(controller.should_auto_step());
    }

    #[test]
    fn test_step_controller_stop() {
        let mut controller = StepController::new();

        controller.active = true;
        controller.step_over_target = Some(0x1000);

        controller.stop();

        assert!(!controller.is_active());
        assert!(controller.step_over_target.is_none());
    }

    #[test]
    fn test_step_controller_reset() {
        let mut controller = StepController::new();

        // Add some state
        controller.total_steps = 10;
        controller.total_instructions = 50;
        controller.call_stack.push_back(CallFrame {
            call_address: 0x1000,
            return_address: 0x1004,
            stack_depth: 0,
            function_name: None,
        });

        controller.reset();

        assert_eq!(controller.total_steps, 0);
        assert_eq!(controller.total_instructions, 0);
        assert_eq!(controller.call_stack_depth(), 0);
    }
}
