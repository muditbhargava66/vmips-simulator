// Unit tests for the debugger module
//
// This module contains comprehensive tests for all debugger components including
// breakpoint management, step control, state inspection, and debugger state.

#[cfg(feature = "debugger")]
mod debugger_tests {
    use std::time::Duration;
    use vmips_rust::debugger::{
        breakpoint_manager::{
            BreakCondition, Breakpoint, DefaultSimulatorState, SimulatorState, WatchTarget,
            WatchType, Watchpoint,
        },
        debugger_state::{DebuggerState, ExecutionState, PerformanceCounters},
        state_inspector::{InspectionScope, OutputFormat},
        step_controller::{AutoStepConfig, StepMode},
        BreakpointManager, InteractiveDebugger, StateInspector, StepController,
    };

    #[test]
    fn test_interactive_debugger_creation() {
        let debugger = InteractiveDebugger::new();
        assert!(!debugger.is_running());
        assert_eq!(debugger.get_breakpoint_count(), 0);
    }

    #[test]
    fn test_breakpoint_manager_basic_operations() {
        let mut manager = BreakpointManager::new();

        // Test adding breakpoints
        assert!(manager.add_breakpoint(0x1000).is_ok());
        assert_eq!(manager.breakpoint_count(), 1);

        // Test duplicate breakpoint
        assert!(manager.add_breakpoint(0x1000).is_err());

        // Test removing breakpoint
        assert!(manager.remove_breakpoint(0x1000));
        assert_eq!(manager.breakpoint_count(), 0);

        // Test removing non-existent breakpoint
        assert!(!manager.remove_breakpoint(0x2000));
    }

    #[test]
    fn test_conditional_breakpoints() {
        let mut manager = BreakpointManager::new();
        let condition = BreakCondition::RegisterEquals("$t0".to_string(), 42);

        assert!(manager
            .add_conditional_breakpoint(0x1000, condition)
            .is_ok());

        // Create test state
        let mut state = DefaultSimulatorState::default();
        state.registers.insert("$t0".to_string(), 42);

        // Should trigger breakpoint
        assert!(manager.check_breakpoint(0x1000, &state));

        // Change register value
        state.registers.insert("$t0".to_string(), 43);

        // Should not trigger breakpoint
        assert!(!manager.check_breakpoint(0x1000, &state));
    }

    #[test]
    fn test_break_conditions() {
        let mut state = DefaultSimulatorState::default();
        state.registers.insert("$t0".to_string(), 42);
        state.registers.insert("$t1".to_string(), 100);
        state.memory.insert(0x1000, 0xDEADBEEF);
        state.instruction_count = 50;

        // Test register conditions
        let reg_equals = BreakCondition::RegisterEquals("$t0".to_string(), 42);
        assert!(reg_equals.evaluate(&state));

        let reg_greater = BreakCondition::RegisterGreaterThan("$t1".to_string(), 50);
        assert!(reg_greater.evaluate(&state));

        let reg_less = BreakCondition::RegisterLessThan("$t0".to_string(), 50);
        assert!(reg_less.evaluate(&state));

        // Test memory conditions
        let mem_equals = BreakCondition::MemoryEquals(0x1000, 0xDEADBEEF);
        assert!(mem_equals.evaluate(&state));

        // Test instruction count condition
        let inst_count = BreakCondition::InstructionCount(25);
        assert!(inst_count.evaluate(&state));

        // Test always condition
        let always = BreakCondition::Always;
        assert!(always.evaluate(&state));
    }

    #[test]
    fn test_watchpoints() {
        let mut manager = BreakpointManager::new();

        let target = WatchTarget::Register("$t0".to_string());
        let condition = BreakCondition::RegisterEquals("$t0".to_string(), 42);

        let watchpoint_id = manager.add_watchpoint(target, WatchType::ReadWrite, condition);
        assert_eq!(manager.watchpoint_count(), 1);

        assert!(manager.remove_watchpoint(watchpoint_id));
        assert_eq!(manager.watchpoint_count(), 0);
    }

    #[test]
    fn test_temporary_breakpoints() {
        let mut manager = BreakpointManager::new();
        let state = DefaultSimulatorState::default();

        assert!(manager.add_temporary_breakpoint(0x1000).is_ok());
        assert_eq!(manager.breakpoint_count(), 1);

        // Temporary breakpoint should trigger and be removed
        assert!(manager.check_breakpoint(0x1000, &state));
        assert_eq!(manager.breakpoint_count(), 0);
    }

    #[test]
    fn test_step_controller() {
        let mut controller = StepController::new();

        // Test step modes
        controller.set_step_mode(StepMode::StepInto);
        assert_eq!(controller.get_current_mode(), &StepMode::StepInto);

        controller.set_step_mode(StepMode::StepOver);
        assert_eq!(controller.get_current_mode(), &StepMode::StepOver);

        // Test step execution
        assert!(controller.should_step(0x1000, 0x1004));
        controller.execute_step();
        assert_eq!(controller.get_step_count(), 1);
    }

    #[test]
    fn test_auto_stepping() {
        let mut controller = StepController::new();
        let config = AutoStepConfig {
            enabled: true,
            interval_ms: 100,
            max_steps: Some(10),
        };

        controller.configure_auto_step(config);
        assert!(controller.is_auto_stepping());

        controller.stop_auto_stepping();
        assert!(!controller.is_auto_stepping());
    }

    #[test]
    fn test_state_inspector() {
        let inspector = StateInspector::new();

        // Test inspection scopes
        let scopes = vec![
            InspectionScope::Registers,
            InspectionScope::Memory {
                start: 0x1000,
                end: 0x1100,
            },
            InspectionScope::Pipeline,
            InspectionScope::Cache,
        ];

        for scope in scopes {
            let result = inspector.inspect_scope(&scope);
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_output_formats() {
        let mut inspector = StateInspector::new();

        // Test different output formats
        inspector.set_output_format(OutputFormat::Text);
        inspector.set_output_format(OutputFormat::Json);
        inspector.set_output_format(OutputFormat::Xml);

        // Should not panic and should handle all formats
    }

    #[test]
    fn test_debugger_state() {
        let mut state = DebuggerState::new();

        // Test initial state
        assert_eq!(state.current_pc, 0);
        assert!(state.is_paused());
        assert_eq!(state.call_stack_depth(), 0);

        // Test state transitions
        state.start_running();
        assert!(state.is_running());

        state.start_stepping();
        assert!(state.is_stepping());

        state.pause();
        assert!(state.is_paused());

        // Test PC updates
        state.update_pc(0x1000);
        assert_eq!(state.current_pc, 0x1000);
        assert_eq!(state.previous_pc, 0);

        state.update_pc(0x1004);
        assert_eq!(state.current_pc, 0x1004);
        assert_eq!(state.previous_pc, 0x1000);
    }

    #[test]
    fn test_performance_counters() {
        let mut counters = PerformanceCounters::new();

        // Test counter operations
        counters.instruction_count = 1000;
        counters.cycle_count = 1200;
        assert_eq!(counters.instructions_per_cycle(), 1000.0 / 1200.0);

        // Test cache metrics
        counters.cache_hits = 800;
        counters.cache_misses = 200;
        assert_eq!(counters.cache_hit_ratio(), 0.8);

        // Test branch prediction
        counters.branch_predictions = 100;
        counters.branch_prediction_hits = 85;
        assert_eq!(counters.branch_prediction_accuracy(), 0.85);

        // Test reset
        counters.reset();
        assert_eq!(counters.instruction_count, 0);
        assert_eq!(counters.cycle_count, 0);
    }

    #[test]
    fn test_breakpoint_hit_tracking() {
        let mut state = DebuggerState::new();

        assert_eq!(state.breakpoints_hit, 0);

        state.breakpoint_hit();
        assert_eq!(state.breakpoints_hit, 1);
        assert!(state.is_paused());

        state.breakpoint_hit();
        assert_eq!(state.breakpoints_hit, 2);
    }

    #[test]
    fn test_execution_state_error_handling() {
        let mut state = DebuggerState::new();

        state.set_error("Test error message".to_string());
        assert!(state.is_error());

        match state.execution_mode {
            ExecutionState::Error(ref msg) => {
                assert_eq!(msg, "Test error message");
            },
            _ => panic!("Expected error state"),
        }
    }

    #[test]
    fn test_session_duration_tracking() {
        let state = DebuggerState::new();
        let duration = state.session_duration();

        // Should be very small since we just created it
        assert!(duration >= 0.0);
        assert!(duration < 1.0); // Less than 1 second
    }

    #[test]
    fn test_call_stack_formatting() {
        let state = DebuggerState::new();
        let formatted = state.format_call_stack();

        assert!(formatted.contains("Call Stack:"));
        assert!(formatted.contains("(empty)"));
    }

    #[test]
    fn test_breakpoint_commands() {
        let mut breakpoint = Breakpoint::new(0x1000);

        // Test commands execution
        breakpoint.commands = vec!["print $t0".to_string(), "info registers".to_string()];

        assert_eq!(breakpoint.commands.len(), 2);
    }

    #[test]
    fn test_breakpoint_ignore_count() {
        let mut breakpoint = Breakpoint::new(0x1000);
        let state = DefaultSimulatorState::default();

        breakpoint.ignore_count = 2;

        // First two hits should be ignored
        assert!(!breakpoint.should_break(0x1000, &state));
        assert_eq!(breakpoint.ignore_counter, 1);

        assert!(!breakpoint.should_break(0x1000, &state));
        assert_eq!(breakpoint.ignore_counter, 2);

        // Third hit should trigger
        assert!(breakpoint.should_break(0x1000, &state));
        assert_eq!(breakpoint.hit_count, 1);
    }

    #[test]
    fn test_memory_range_watchpoint() {
        let target = WatchTarget::MemoryRange(0x1000, 0x1100);

        match target {
            WatchTarget::MemoryRange(start, end) => {
                assert_eq!(start, 0x1000);
                assert_eq!(end, 0x1100);
            },
            _ => panic!("Expected memory range target"),
        }
    }

    #[test]
    fn test_watch_types() {
        let read_watch = WatchType::Read;
        let write_watch = WatchType::Write;
        let readwrite_watch = WatchType::ReadWrite;

        assert_ne!(read_watch, write_watch);
        assert_ne!(write_watch, readwrite_watch);
        assert_ne!(read_watch, readwrite_watch);
    }

    #[test]
    fn test_breakpoint_manager_global_enable_disable() {
        let mut manager = BreakpointManager::new();
        let state = DefaultSimulatorState::default();

        manager.add_breakpoint(0x1000).unwrap();

        // Disable globally
        manager.set_enabled(false);
        assert!(!manager.check_breakpoint(0x1000, &state));

        // Re-enable globally
        manager.set_enabled(true);
        assert!(manager.check_breakpoint(0x1000, &state));
    }

    #[test]
    fn test_clear_all_operations() {
        let mut manager = BreakpointManager::new();

        // Add some breakpoints and watchpoints
        manager.add_breakpoint(0x1000).unwrap();
        manager.add_breakpoint(0x2000).unwrap();
        manager.add_watchpoint(
            WatchTarget::Register("$t0".to_string()),
            WatchType::ReadWrite,
            BreakCondition::Always,
        );

        assert_eq!(manager.breakpoint_count(), 2);
        assert_eq!(manager.watchpoint_count(), 1);

        // Clear all
        manager.clear_all_breakpoints();
        manager.clear_all_watchpoints();

        assert_eq!(manager.breakpoint_count(), 0);
        assert_eq!(manager.watchpoint_count(), 0);
    }
}
