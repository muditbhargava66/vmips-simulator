// # Interactive Debugger
//
// This module provides comprehensive debugging capabilities for the VMIPS simulator,
// including breakpoint management, step-by-step execution control, and deep state
// inspection capabilities.

pub mod breakpoint_manager;
pub mod commands;
pub mod debugger_state;
pub mod state_inspector;
pub mod step_controller;

use crate::debugger::debugger_state::ExecutionState;
use std::sync::{Arc, Mutex};

pub use breakpoint_manager::{BreakCondition, Breakpoint, BreakpointManager, SimulatorState};
pub use commands::{CommandResult, DebugCommand};
pub use debugger_state::{DebuggerState, PerformanceCounters};
pub use state_inspector::{InspectionResult, InspectionTarget, StateInspector};
pub use step_controller::{StepController, StepMode};

/// The main debugger interface that coordinates all debugging functionality
pub struct InteractiveDebugger {
    /// Breakpoint management system
    pub breakpoint_manager: BreakpointManager,

    /// Step execution controller
    pub step_controller: StepController,

    /// State inspection system
    pub state_inspector: StateInspector,

    /// Current debugger state
    pub debugger_state: Arc<Mutex<DebuggerState>>,

    /// Command history for debugging sessions
    pub command_history: Vec<DebugCommand>,

    /// Whether debugging is currently active
    pub active: bool,
}

impl InteractiveDebugger {
    /// Check if the debugger is currently running
    pub fn is_running(&self) -> bool {
        self.active
    }

    /// Get the total number of breakpoints
    pub fn get_breakpoint_count(&self) -> usize {
        self.breakpoint_manager.breakpoint_count()
    }

    /// Create a new interactive debugger instance
    pub fn new() -> Self {
        Self {
            breakpoint_manager: BreakpointManager::new(),
            step_controller: StepController::new(),
            state_inspector: StateInspector::new(),
            debugger_state: Arc::new(Mutex::new(DebuggerState::new())),
            command_history: Vec::new(),
            active: false,
        }
    }

    /// Start a debugging session
    pub fn start_session(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.active = true;
        log::info!("Interactive debugging session started");

        // Initialize debugger state
        {
            let mut state = self.debugger_state.lock().unwrap();
            state.reset();
            state.execution_mode = ExecutionState::Paused;
        }

        Ok(())
    }

    /// End the current debugging session
    pub fn end_session(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.active = false;
        log::info!("Interactive debugging session ended");

        // Clean up state
        self.breakpoint_manager.clear_all_breakpoints();
        self.command_history.clear();

        Ok(())
    }

    /// Execute a debug command
    pub fn execute_command(&mut self, command: DebugCommand) -> CommandResult {
        if !self.active {
            return CommandResult::Error("Debugging session not active".to_string());
        }

        // Store command in history
        self.command_history.push(command.clone());

        // Execute the command based on its type
        match command {
            DebugCommand::SetBreakpoint { address } => {
                match self.breakpoint_manager.add_breakpoint(address) {
                    Ok(_) => CommandResult::Success(format!(
                        "Breakpoint set at address 0x{:08x}",
                        address
                    )),
                    Err(e) => CommandResult::Error(format!("Failed to set breakpoint: {}", e)),
                }
            },
            DebugCommand::RemoveBreakpoint { address } => {
                if self.breakpoint_manager.remove_breakpoint(address) {
                    CommandResult::Success(format!(
                        "Breakpoint removed from address 0x{:08x}",
                        address
                    ))
                } else {
                    CommandResult::Error(format!(
                        "No breakpoint found at address 0x{:08x}",
                        address
                    ))
                }
            },
            DebugCommand::ListBreakpoints => {
                let breakpoints = self.breakpoint_manager.list_breakpoints();
                let mut result = String::from("Active breakpoints:\n");
                for bp in breakpoints {
                    result.push_str(&format!(
                        "  0x{:08x}: {} (hits: {})\n",
                        bp.address,
                        if bp.enabled { "enabled" } else { "disabled" },
                        bp.hit_count
                    ));
                }
                CommandResult::Success(result)
            },
            DebugCommand::Step { count } => {
                match self.step_controller.step_single(count.unwrap_or(1)) {
                    Ok(_) => CommandResult::Success("Step executed".to_string()),
                    Err(e) => CommandResult::Error(format!("Step failed: {}", e)),
                }
            },
            DebugCommand::Continue => match self.step_controller.continue_execution() {
                Ok(_) => CommandResult::Success("Continuing execution".to_string()),
                Err(e) => CommandResult::Error(format!("Continue failed: {}", e)),
            },
            DebugCommand::InspectRegisters => match self.state_inspector.inspect_registers() {
                Ok(result) => CommandResult::Success(format!("Registers:\n{}", result)),
                Err(e) => CommandResult::Error(format!("Failed to inspect registers: {}", e)),
            },
            DebugCommand::InspectMemory { address, length } => {
                match self
                    .state_inspector
                    .inspect_memory(address, length.unwrap_or(16))
                {
                    Ok(result) => {
                        CommandResult::Success(format!("Memory at 0x{:08x}:\n{}", address, result))
                    },
                    Err(e) => CommandResult::Error(format!("Failed to inspect memory: {}", e)),
                }
            },
            DebugCommand::InspectPipeline => match self.state_inspector.inspect_pipeline() {
                Ok(result) => CommandResult::Success(format!("Pipeline state:\n{}", result)),
                Err(e) => CommandResult::Error(format!("Failed to inspect pipeline: {}", e)),
            },
            DebugCommand::ShowHelp => CommandResult::Success(self.get_help_text()),
            DebugCommand::SetConditionalBreakpoint {
                condition: _,
                address: _,
            } => {
                // TODO: Implement conditional breakpoint logic
                log::warn!("Conditional breakpoints are not yet implemented");
                CommandResult::Error("Conditional breakpoints not yet implemented".to_string())
            },
            DebugCommand::SetWatchpoint {
                target: _,
                condition: _,
            } => {
                // TODO: Implement watchpoint logic
                log::warn!("Watchpoints are not yet implemented");
                CommandResult::Error("Watchpoints not yet implemented".to_string())
            },
            DebugCommand::StepOver => match self.step_controller.step_over() {
                Ok(_) => CommandResult::Success("Step over executed".to_string()),
                Err(e) => CommandResult::Error(format!("Step over failed: {}", e)),
            },
            DebugCommand::StepInto => match self.step_controller.step_into() {
                Ok(_) => CommandResult::Success("Step into executed".to_string()),
                Err(e) => CommandResult::Error(format!("Step into failed: {}", e)),
            },
            DebugCommand::StepOut => match self.step_controller.step_out() {
                Ok(_) => CommandResult::Success("Step out executed".to_string()),
                Err(e) => CommandResult::Error(format!("Step out failed: {}", e)),
            },
            DebugCommand::ContinueFor { instruction_count } => {
                match self.step_controller.step_single(instruction_count) {
                    Ok(_) => CommandResult::Success(format!(
                        "Executed {} instructions",
                        instruction_count
                    )),
                    Err(e) => CommandResult::Error(format!("Continue for failed: {}", e)),
                }
            },
            DebugCommand::InspectRegister { register } => {
                match self.state_inspector.inspect_register(&register) {
                    Ok(result) => {
                        CommandResult::Success(format!("Register {}:\n{}", register, result))
                    },
                    Err(e) => CommandResult::Error(format!("Failed to inspect register: {}", e)),
                }
            },
            DebugCommand::InspectCache => match self.state_inspector.inspect_cache(None) {
                Ok(result) => CommandResult::Success(format!("Cache state:\n{}", result)),
                Err(e) => CommandResult::Error(format!("Failed to inspect cache: {}", e)),
            },
            DebugCommand::ShowBacktrace => {
                let stats = self.step_controller.get_statistics();
                CommandResult::Success(format!("Call stack depth: {}", stats.call_stack_depth))
            },
            DebugCommand::ShowStats => {
                let stats = self.step_controller.get_statistics();
                CommandResult::Success(format!(
                    "Performance Statistics:\n  Total steps: {}\n  Total instructions: {}\n  Average IPS: {:.2}\n  Call stack depth: {}",
                    stats.total_steps,
                    stats.total_instructions,
                    stats.average_instructions_per_step,
                    stats.call_stack_depth
                ))
            },
            DebugCommand::ResetStats => {
                self.step_controller.reset();
                CommandResult::Success("Performance statistics reset".to_string())
            },
            DebugCommand::SetAutoStep {
                enabled,
                interval_ms,
            } => {
                let interval = interval_ms.map(|ms| std::time::Duration::from_millis(ms));
                self.step_controller.set_auto_step(enabled, interval);
                CommandResult::Success(format!(
                    "Auto-step {}",
                    if enabled { "enabled" } else { "disabled" }
                ))
            },
            DebugCommand::Quit => {
                self.end_session().ok();
                CommandResult::Success("Debugger session ended".to_string())
            },
        }
    }

    /// Check if execution should pause at the current state
    pub fn should_pause(&mut self, pc: u32, state: &dyn SimulatorState) -> bool {
        self.breakpoint_manager.check_breakpoint(pc, state)
    }

    /// Update debugger state with current simulation state
    pub fn update_state(&mut self, pc: u32, instruction: Option<u32>) {
        let mut state = self.debugger_state.lock().unwrap();
        state.current_pc = pc;
        state.last_instruction = instruction;
        state.performance_counters.instruction_count += 1;
    }

    /// Get help text for available commands
    fn get_help_text(&self) -> String {
        r#"Available debugger commands:

Breakpoint Commands:
  break <address>     - Set breakpoint at address
  delete <address>    - Remove breakpoint at address
  info breakpoints    - List all breakpoints

Execution Control:
  step [count]        - Execute one or more instructions
  next               - Step over function calls
  continue           - Continue execution until breakpoint
  
State Inspection:
  info registers     - Show register contents
  info memory <addr> - Show memory contents
  info pipeline      - Show pipeline state
  info cache         - Show cache statistics

General:
  help               - Show this help text
  quit               - End debugging session
"#
        .to_string()
    }
}

impl Default for InteractiveDebugger {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_debugger_creation() {
        let debugger = InteractiveDebugger::new();
        assert!(!debugger.active);
        assert_eq!(debugger.command_history.len(), 0);
    }

    #[test]
    fn test_start_end_session() {
        let mut debugger = InteractiveDebugger::new();

        assert!(debugger.start_session().is_ok());
        assert!(debugger.active);

        assert!(debugger.end_session().is_ok());
        assert!(!debugger.active);
    }

    #[test]
    fn test_command_execution_when_inactive() {
        let mut debugger = InteractiveDebugger::new();
        let command = DebugCommand::ShowHelp;

        let result = debugger.execute_command(command);
        match result {
            CommandResult::Error(msg) => assert!(msg.contains("not active")),
            _ => panic!("Expected error when debugger not active"),
        }
    }
}
